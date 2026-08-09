//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_007";
regexity::regex!(Native0, "%\\(([^)]+)\\)s", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "%\\(([^)]+)\\)s", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "@(\\w+)@", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "@(\\w+)@", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "WildStar\\('(\\w+)'\\)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "WildStar\\('(\\w+)'\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "WildPlus\\('(\\w+)'\\)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "WildPlus\\('(\\w+)'\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "L\\(([^)]+),\\s+([^)]+)\\)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "L\\(([^)]+),\\s+([^)]+)\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "AWS4-HMAC-SHA256 Credential=(?P<access_key>\\w+)/\\d+/(?P<signing_region>[a-z0-9-]+)/",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "AWS4-HMAC-SHA256 Credential=(?P<access_key>\\w+)/\\d+/(?P<signing_region>[a-z0-9-]+)/",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\[([^\\]]+)\\]\\([^)]+\\)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\[([^\\]]+)\\]\\([^)]+\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ":ref:`(.+) <.*>`", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ":ref:`(.+) <.*>`", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "In \\[(\\d+)\\]:\\s?(.*)\\s*", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "In \\[(\\d+)\\]:\\s?(.*)\\s*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "Out\\[(\\d+)\\]:\\s?(.*)\\s*", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "Out\\[(\\d+)\\]:\\s?(.*)\\s*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "<span class=\"emoji emoji(.{1,10})\"></span>",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "<span class=\"emoji emoji(.{1,10})\"></span>",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\\\caption\\{\\\\textbf\\{(.*?)\\}",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\\\caption\\{\\\\textbf\\{(.*?)\\}",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<map id=\"(.*?)\"", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<map id=\"(.*?)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ":\\((.*?)\\):", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ":\\((.*?)\\):", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "loss=\\'(.*?)\\'", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "loss=\\'(.*?)\\'", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\((.*?)\\)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\((.*?)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "dataset=\\'(.*?)\\'", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "dataset=\\'(.*?)\\'", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<source src=\\\"(.*?)\\\"", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<source src=\\\"(.*?)\\\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "model_dir=\\'(.*?)\\'", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "model_dir=\\'(.*?)\\'", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "```dax\\n(.*?)```", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "```dax\\n(.*?)```", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "cs=(.*?),", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "cs=(.*?),", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Total elapsed time \\(h:m:s\\): (.*?)\\n",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Total elapsed time \\(h:m:s\\): (.*?)\\n",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "docs/(.*)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "docs/(.*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "Authorization: Basic(.*)", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "Authorization: Basic(.*)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\(([^)]*)\\)\\*(\\d+)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\(([^)]*)\\)\\*(\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "CCM_RecentlyUsedApps\0\0(?P<additional_product_codes>[^\0]*)\0\0(?P<company_name>[^\0]*)\0\0(?P<explorer_file_name>[^\0]*)\0\0(?P<file_description>[^\0]*)\0\0(?P<file_properties_hash>[^\0]*)\0\0(?P<file_version>[^\0]*)\0\0(?P<folder_path>[^\0]*)\0\0(?P<last_used_time>[^\0]*)\0\0(?P<last_user_name>[^\0]*)\0\0(?P<msi_display_name>[^\0]*)\0\0(?P<msi_publisher>[^\0]*)\0\0(?P<msi_version>[^\0]*)\0\0(?P<original_file_name>[^\0]*)\0\0(?P<product_language>[^\0]*)\0\0(?P<product_name>[^\0]*)\0\0(?P<product_version>[^\0]*)\0\0(?P<software_properties_hash>[^\0]*)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "CCM_RecentlyUsedApps\0\0(?P<additional_product_codes>[^\0]*)\0\0(?P<company_name>[^\0]*)\0\0(?P<explorer_file_name>[^\0]*)\0\0(?P<file_description>[^\0]*)\0\0(?P<file_properties_hash>[^\0]*)\0\0(?P<file_version>[^\0]*)\0\0(?P<folder_path>[^\0]*)\0\0(?P<last_used_time>[^\0]*)\0\0(?P<last_user_name>[^\0]*)\0\0(?P<msi_display_name>[^\0]*)\0\0(?P<msi_publisher>[^\0]*)\0\0(?P<msi_version>[^\0]*)\0\0(?P<original_file_name>[^\0]*)\0\0(?P<product_language>[^\0]*)\0\0(?P<product_name>[^\0]*)\0\0(?P<product_version>[^\0]*)\0\0(?P<software_properties_hash>[^\0]*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\[!INCLUDE\\[([^\\]]*)\\]\\(includes/([^)]*)\\)\\]",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\[!INCLUDE\\[([^\\]]*)\\]\\(includes/([^)]*)\\)\\]",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "order\\[(\\d*)\\]\\[(\\w*)\\]", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "order\\[(\\d*)\\]\\[(\\w*)\\]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "<tool_call>([^\\n]*)\\n(.*)</tool_call>",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "<tool_call>([^\\n]*)\\n(.*)</tool_call>",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\{([^}]*)\\}", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\{([^}]*)\\}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 403usize,
        id: "c9a2e7c48365be31",
        pattern: "%\\(([^)]+)\\)s",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/configparser.py#L429",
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
        index: 15146usize,
        id: "ca18716b9a15fbc4",
        pattern: "@(\\w+)@",
        engine: "Python re",
        url: "https://github.com/SAQ-047/Data-Analysis/blob/50f156f0784962e525658b8cf4adb7d54387629a/newvenv/Lib/site-packages/numpy/distutils/conv_template.py#L210",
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
        index: 5242usize,
        id: "e9036c47bddb4797",
        pattern: "WildStar\\('(\\w+)'\\)",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/matchpy_connector.py#L198",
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
        index: 5241usize,
        id: "f0a1a73a2b2311c3",
        pattern: "WildPlus\\('(\\w+)'\\)",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/matchpy_connector.py#L197",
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
        index: 4933usize,
        id: "3db0a350be0d78cc",
        pattern: "L\\(([^)]+),\\s+([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/galaxy.py#L937",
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
        index: 4598usize,
        id: "b3314de8dee51a3e",
        pattern: "AWS4-HMAC-SHA256 Credential=(?P<access_key>\\w+)/\\d+/(?P<signing_region>[a-z0-9-]+)/",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/monitoring.py#L334",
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
        index: 7358usize,
        id: "73041bef9c864de1",
        pattern: "\\[([^\\]]+)\\]\\([^)]+\\)",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/docs.py#L67",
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
        index: 3738usize,
        id: "a14418bd1e3ae66c",
        pattern: ":ref:`(.+) <.*>`",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/deprecations.py#L307",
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
        index: 4913usize,
        id: "21b48d4de8e369a2",
        pattern: "In \\[(\\d+)\\]:\\s?(.*)\\s*",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/sphinxext/ipython_directive.py#L1102",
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
        index: 5041usize,
        id: "b753a3cf5289fb43",
        pattern: "Out\\[(\\d+)\\]:\\s?(.*)\\s*",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/sphinxext/ipython_directive.py#L1104",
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
        index: 14898usize,
        id: "f69343ad6bac130a",
        pattern: "<span class=\"emoji emoji(.{1,10})\"></span>",
        engine: "Python re",
        url: "https://github.com/littlecodersh/ItChat/blob/d5ce5db32ca15cef8eefa548a438a9fcc4502a6d/itchat/utils.py#L19",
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
        index: 15016usize,
        id: "0b12b4578828128a",
        pattern: "<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
        engine: "Python re",
        url: "https://github.com/davidpany/WMI_Forensics/blob/0ab08dca7938d26846497be9e450b7bb2ca7fff3/CCM_RUA_Finder.py#L250",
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
        index: 15452usize,
        id: "2fa05bcbe7a36ad1",
        pattern: "\\\\caption\\{\\\\textbf\\{(.*?)\\}",
        engine: "Python re",
        url: "https://github.com/elliottower/evaluation-warrant-paper/blob/c3d9366bf766047eed6776bf6b96cea2baabd014/tools/verify_scope_scorecards.py#L39",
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
        index: 4419usize,
        id: "42090e84fd0379ed",
        pattern: "<map id=\"(.*?)\"",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/graphviz.py#L51",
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
        index: 14944usize,
        id: "4f2234dc019485ca",
        pattern: ":\\((.*?)\\):",
        engine: "Python re",
        url: "https://github.com/allenai/lumos/blob/146dd9d61bb295582e9e432980f60b9ff4ecfe5c/eval/gsm/utils.py#L45",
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
        index: 14976usize,
        id: "98bd0da733366ec9",
        pattern: "loss=\\'(.*?)\\'",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L12",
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
        index: 6372usize,
        id: "bd9de891f223b34c",
        pattern: "\\((.*?)\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/auxfuncs.py#L440",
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
        index: 14975usize,
        id: "bf812f0018c860d8",
        pattern: "dataset=\\'(.*?)\\'",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L11",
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
        index: 15041usize,
        id: "c901cce455b388d5",
        pattern: "<source src=\\\"(.*?)\\\"",
        engine: "Python re",
        url: "https://github.com/CineMingle/CineMingle/blob/559857d3400d6c1d7fa0571ba0b60164d8b5b959/scrapinglib/jav321.py#L48",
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
        index: 14974usize,
        id: "df9b4e46dc9fe495",
        pattern: "model_dir=\\'(.*?)\\'",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L10",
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
        index: 15344usize,
        id: "e7a9bc3560566776",
        pattern: "```dax\\n(.*?)```",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L423",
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
        index: 14977usize,
        id: "f742837d294abe7e",
        pattern: "cs=(.*?),",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L13",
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
        index: 14983usize,
        id: "fd0c95e80363ba69",
        pattern: "Total elapsed time \\(h:m:s\\): (.*?)\\n",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L19",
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
        index: 15596usize,
        id: "f33eae47bb9877c8",
        pattern: "<arg_key>(.*?)</arg_key>\\s*<arg_value>(.*?)</arg_value>",
        engine: "Python re",
        url: "https://github.com/netpreme/vllm_xmem/blob/47dafbbe91d681498347edbb949ed0b354cec923/vllm/tool_parsers/glm4_moe_tool_parser.py#L72",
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
        index: 13218usize,
        id: "26306614bc8da550",
        pattern: "docs/(.*)",
        engine: "Python re",
        url: "https://github.com/tiangolo/typer/blob/407d924044759cf9687662cd9638e940664a70f9/scripts/deploy_docs_status.py#L84",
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
        index: 14911usize,
        id: "3a7ef81aa22c8c15",
        pattern: "Authorization: Basic(.*)",
        engine: "Python re",
        url: "https://github.com/HatBoy/Pcap-Analyzer/blob/70a97b9180033aa5df72ad0960a74980852b98d6/app/utils/except_info.py#L62",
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
        index: 6391usize,
        id: "304e7c901a93b220",
        pattern: "\\(([^)]*)\\)\\*(\\d+)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L141",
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
        index: 15017usize,
        id: "47702c7c03a7b403",
        pattern: "CCM_RecentlyUsedApps\0\0(?P<additional_product_codes>[^\0]*)\0\0(?P<company_name>[^\0]*)\0\0(?P<explorer_file_name>[^\0]*)\0\0(?P<file_description>[^\0]*)\0\0(?P<file_properties_hash>[^\0]*)\0\0(?P<file_version>[^\0]*)\0\0(?P<folder_path>[^\0]*)\0\0(?P<last_used_time>[^\0]*)\0\0(?P<last_user_name>[^\0]*)\0\0(?P<msi_display_name>[^\0]*)\0\0(?P<msi_publisher>[^\0]*)\0\0(?P<msi_version>[^\0]*)\0\0(?P<original_file_name>[^\0]*)\0\0(?P<product_language>[^\0]*)\0\0(?P<product_name>[^\0]*)\0\0(?P<product_version>[^\0]*)\0\0(?P<software_properties_hash>[^\0]*)",
        engine: "Python re",
        url: "https://github.com/davidpany/WMI_Forensics/blob/0ab08dca7938d26846497be9e450b7bb2ca7fff3/CCM_RUA_Finder.py#L273",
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
        index: 15343usize,
        id: "2c0f438a042acf43",
        pattern: "\\[!INCLUDE\\[([^\\]]*)\\]\\(includes/([^)]*)\\)\\]",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L418",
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
        index: 14928usize,
        id: "3bbe746d3ecd8720",
        pattern: "order\\[(\\d*)\\]\\[(\\w*)\\]",
        engine: "Python re",
        url: "https://github.com/cve-search/cve-search/blob/2e25b80902ae3dfe12c2671b249d69e7944d9748/lib/DatabasePlugins/mongodb.py#L275",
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
        index: 15595usize,
        id: "493f8fe64e743a08",
        pattern: "<tool_call>([^\\n]*)\\n(.*)</tool_call>",
        engine: "Python re",
        url: "https://github.com/netpreme/vllm_xmem/blob/47dafbbe91d681498347edbb949ed0b354cec923/vllm/tool_parsers/glm4_moe_tool_parser.py#L69",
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
        index: 8469usize,
        id: "1678578286676905",
        pattern: "\\{([^}]*)\\}",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L1429",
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
    fn setup_rust_c9a2e7c48365be31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C9A2E7C48365BE31, GROUP_NAME, "count_rust_s_c9a2e7c48365be31")]
    #[bench::empty(args = (0usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9a2e7c48365be31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9a2e7c48365be31)]
    fn rust_c9a2e7c48365be31(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9a2e7c48365be31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9a2e7c48365be31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9A2E7C48365BE31,
        GROUP_NAME,
        "count_rust_s_c9a2e7c48365be31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9a2e7c48365be31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9a2e7c48365be31)]
    fn reference_c9a2e7c48365be31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9a2e7c48365be31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca18716b9a15fbc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CA18716B9A15FBC4, GROUP_NAME, "count_python_w_ca18716b9a15fbc4")]
    #[bench::empty(args = (0usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca18716b9a15fbc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca18716b9a15fbc4)]
    fn native_ca18716b9a15fbc4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca18716b9a15fbc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca18716b9a15fbc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CA18716B9A15FBC4, GROUP_NAME, "count_rust_w_ca18716b9a15fbc4")]
    #[bench::empty(args = (0usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca18716b9a15fbc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca18716b9a15fbc4)]
    fn rust_ca18716b9a15fbc4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca18716b9a15fbc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca18716b9a15fbc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA18716B9A15FBC4,
        GROUP_NAME,
        "count_rust_w_ca18716b9a15fbc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca18716b9a15fbc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca18716b9a15fbc4)]
    fn reference_ca18716b9a15fbc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca18716b9a15fbc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9036c47bddb4797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9036C47BDDB4797,
        GROUP_NAME,
        "count_python_wildstar_w_e9036c47bddb4797"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9036c47bddb4797)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9036c47bddb4797)]
    fn native_e9036c47bddb4797(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9036c47bddb4797"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9036c47bddb4797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9036C47BDDB4797,
        GROUP_NAME,
        "count_rust_wildstar_w_e9036c47bddb4797"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9036c47bddb4797)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9036c47bddb4797)]
    fn rust_e9036c47bddb4797(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9036c47bddb4797"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9036c47bddb4797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9036C47BDDB4797,
        GROUP_NAME,
        "count_rust_wildstar_w_e9036c47bddb4797"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9036c47bddb4797)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9036c47bddb4797)]
    fn reference_e9036c47bddb4797(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9036c47bddb4797"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0a1a73a2b2311c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0A1A73A2B2311C3,
        GROUP_NAME,
        "count_python_wildplus_w_f0a1a73a2b2311c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0a1a73a2b2311c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0a1a73a2b2311c3)]
    fn native_f0a1a73a2b2311c3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0a1a73a2b2311c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0a1a73a2b2311c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0A1A73A2B2311C3,
        GROUP_NAME,
        "count_rust_wildplus_w_f0a1a73a2b2311c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0a1a73a2b2311c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0a1a73a2b2311c3)]
    fn rust_f0a1a73a2b2311c3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0a1a73a2b2311c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0a1a73a2b2311c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0A1A73A2B2311C3,
        GROUP_NAME,
        "count_rust_wildplus_w_f0a1a73a2b2311c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0a1a73a2b2311c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0a1a73a2b2311c3)]
    fn reference_f0a1a73a2b2311c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0a1a73a2b2311c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3db0a350be0d78cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DB0A350BE0D78CC,
        GROUP_NAME,
        "count_python_l_s_3db0a350be0d78cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3db0a350be0d78cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3db0a350be0d78cc)]
    fn native_3db0a350be0d78cc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3db0a350be0d78cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db0a350be0d78cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3DB0A350BE0D78CC, GROUP_NAME, "count_rust_l_s_3db0a350be0d78cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db0a350be0d78cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db0a350be0d78cc)]
    fn rust_3db0a350be0d78cc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db0a350be0d78cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db0a350be0d78cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB0A350BE0D78CC,
        GROUP_NAME,
        "count_rust_l_s_3db0a350be0d78cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db0a350be0d78cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db0a350be0d78cc)]
    fn reference_3db0a350be0d78cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db0a350be0d78cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3314de8dee51a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3314DE8DEE51A3E,
        GROUP_NAME,
        "count_python_aws4_hmac_sha256_credential_b3314de8dee51a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3314de8dee51a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3314de8dee51a3e)]
    fn native_b3314de8dee51a3e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3314de8dee51a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3314de8dee51a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3314DE8DEE51A3E,
        GROUP_NAME,
        "count_rust_aws4_hmac_sha256_credential_b3314de8dee51a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3314de8dee51a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3314de8dee51a3e)]
    fn rust_b3314de8dee51a3e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3314de8dee51a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3314de8dee51a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3314DE8DEE51A3E,
        GROUP_NAME,
        "count_rust_aws4_hmac_sha256_credential_b3314de8dee51a3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3314de8dee51a3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3314de8dee51a3e)]
    fn reference_b3314de8dee51a3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3314de8dee51a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73041bef9c864de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73041BEF9C864DE1,
        GROUP_NAME,
        "count_python_pattern_73041bef9c864de1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73041bef9c864de1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73041bef9c864de1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73041bef9c864de1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73041bef9c864de1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73041bef9c864de1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73041bef9c864de1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73041bef9c864de1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73041bef9c864de1)]
    #[bench::space_run(args = (8usize), setup = setup_native_73041bef9c864de1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73041bef9c864de1)]
    #[bench::alternating(args = (10usize), setup = setup_native_73041bef9c864de1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73041bef9c864de1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73041bef9c864de1)]
    fn native_73041bef9c864de1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73041bef9c864de1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73041bef9c864de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73041BEF9C864DE1,
        GROUP_NAME,
        "count_rust_pattern_73041bef9c864de1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73041bef9c864de1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73041bef9c864de1)]
    fn rust_73041bef9c864de1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73041bef9c864de1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73041bef9c864de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73041BEF9C864DE1,
        GROUP_NAME,
        "count_rust_pattern_73041bef9c864de1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73041bef9c864de1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73041bef9c864de1)]
    fn reference_73041bef9c864de1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73041bef9c864de1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a14418bd1e3ae66c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A14418BD1E3AE66C, GROUP_NAME, "count_rust_ref_a14418bd1e3ae66c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a14418bd1e3ae66c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a14418bd1e3ae66c)]
    fn rust_a14418bd1e3ae66c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a14418bd1e3ae66c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a14418bd1e3ae66c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A14418BD1E3AE66C,
        GROUP_NAME,
        "count_rust_ref_a14418bd1e3ae66c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a14418bd1e3ae66c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a14418bd1e3ae66c)]
    fn reference_a14418bd1e3ae66c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a14418bd1e3ae66c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21b48d4de8e369a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21B48D4DE8E369A2,
        GROUP_NAME,
        "count_python_in_d_s_s_21b48d4de8e369a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21b48d4de8e369a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21b48d4de8e369a2)]
    fn native_21b48d4de8e369a2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21b48d4de8e369a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21b48d4de8e369a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21B48D4DE8E369A2,
        GROUP_NAME,
        "count_rust_in_d_s_s_21b48d4de8e369a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21b48d4de8e369a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21b48d4de8e369a2)]
    fn rust_21b48d4de8e369a2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21b48d4de8e369a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21b48d4de8e369a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21B48D4DE8E369A2,
        GROUP_NAME,
        "count_rust_in_d_s_s_21b48d4de8e369a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21b48d4de8e369a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21b48d4de8e369a2)]
    fn reference_21b48d4de8e369a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21b48d4de8e369a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b753a3cf5289fb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B753A3CF5289FB43,
        GROUP_NAME,
        "count_python_out_d_s_s_b753a3cf5289fb43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::space_run(args = (8usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::alternating(args = (10usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b753a3cf5289fb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b753a3cf5289fb43)]
    fn native_b753a3cf5289fb43(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b753a3cf5289fb43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b753a3cf5289fb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B753A3CF5289FB43,
        GROUP_NAME,
        "count_rust_out_d_s_s_b753a3cf5289fb43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b753a3cf5289fb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b753a3cf5289fb43)]
    fn rust_b753a3cf5289fb43(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b753a3cf5289fb43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b753a3cf5289fb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B753A3CF5289FB43,
        GROUP_NAME,
        "count_rust_out_d_s_s_b753a3cf5289fb43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b753a3cf5289fb43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b753a3cf5289fb43)]
    fn reference_b753a3cf5289fb43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b753a3cf5289fb43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f69343ad6bac130a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F69343AD6BAC130A,
        GROUP_NAME,
        "count_python_span_class_emoji_emoji_f69343ad6bac130a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f69343ad6bac130a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f69343ad6bac130a)]
    fn native_f69343ad6bac130a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f69343ad6bac130a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f69343ad6bac130a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F69343AD6BAC130A,
        GROUP_NAME,
        "count_rust_span_class_emoji_emoji_f69343ad6bac130a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f69343ad6bac130a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f69343ad6bac130a)]
    fn rust_f69343ad6bac130a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f69343ad6bac130a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f69343ad6bac130a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F69343AD6BAC130A,
        GROUP_NAME,
        "count_rust_span_class_emoji_emoji_f69343ad6bac130a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f69343ad6bac130a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f69343ad6bac130a)]
    fn reference_f69343ad6bac130a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f69343ad6bac130a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b12b4578828128a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B12B4578828128A,
        GROUP_NAME,
        "count_python_ccm_recentlyusedapps_additio_0b12b4578828128a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b12b4578828128a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b12b4578828128a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b12b4578828128a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b12b4578828128a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b12b4578828128a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b12b4578828128a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b12b4578828128a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b12b4578828128a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b12b4578828128a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b12b4578828128a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b12b4578828128a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b12b4578828128a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b12b4578828128a)]
    fn native_0b12b4578828128a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b12b4578828128a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b12b4578828128a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B12B4578828128A,
        GROUP_NAME,
        "count_rust_ccm_recentlyusedapps_additio_0b12b4578828128a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b12b4578828128a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b12b4578828128a)]
    fn rust_0b12b4578828128a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b12b4578828128a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b12b4578828128a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B12B4578828128A,
        GROUP_NAME,
        "count_rust_ccm_recentlyusedapps_additio_0b12b4578828128a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b12b4578828128a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b12b4578828128a)]
    fn reference_0b12b4578828128a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b12b4578828128a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fa05bcbe7a36ad1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FA05BCBE7A36AD1,
        GROUP_NAME,
        "count_rust_caption_textbf_2fa05bcbe7a36ad1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fa05bcbe7a36ad1)]
    fn rust_2fa05bcbe7a36ad1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fa05bcbe7a36ad1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fa05bcbe7a36ad1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FA05BCBE7A36AD1,
        GROUP_NAME,
        "count_rust_caption_textbf_2fa05bcbe7a36ad1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fa05bcbe7a36ad1)]
    fn reference_2fa05bcbe7a36ad1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fa05bcbe7a36ad1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42090e84fd0379ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42090E84FD0379ED,
        GROUP_NAME,
        "count_rust_map_id_42090e84fd0379ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42090e84fd0379ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42090e84fd0379ed)]
    fn rust_42090e84fd0379ed(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42090e84fd0379ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42090e84fd0379ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42090E84FD0379ED,
        GROUP_NAME,
        "count_rust_map_id_42090e84fd0379ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42090e84fd0379ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42090e84fd0379ed)]
    fn reference_42090e84fd0379ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42090e84fd0379ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f2234dc019485ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F2234DC019485CA,
        GROUP_NAME,
        "count_rust_pattern_4f2234dc019485ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f2234dc019485ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f2234dc019485ca)]
    fn rust_4f2234dc019485ca(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f2234dc019485ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f2234dc019485ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F2234DC019485CA,
        GROUP_NAME,
        "count_rust_pattern_4f2234dc019485ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f2234dc019485ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f2234dc019485ca)]
    fn reference_4f2234dc019485ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f2234dc019485ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98bd0da733366ec9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98BD0DA733366EC9, GROUP_NAME, "count_rust_loss_98bd0da733366ec9")]
    #[bench::empty(args = (0usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98bd0da733366ec9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98bd0da733366ec9)]
    fn rust_98bd0da733366ec9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98bd0da733366ec9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98bd0da733366ec9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98BD0DA733366EC9,
        GROUP_NAME,
        "count_rust_loss_98bd0da733366ec9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98bd0da733366ec9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98bd0da733366ec9)]
    fn reference_98bd0da733366ec9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98bd0da733366ec9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd9de891f223b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD9DE891F223B34C,
        GROUP_NAME,
        "count_python_pattern_bd9de891f223b34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd9de891f223b34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd9de891f223b34c)]
    fn native_bd9de891f223b34c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd9de891f223b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd9de891f223b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD9DE891F223B34C,
        GROUP_NAME,
        "count_rust_pattern_bd9de891f223b34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd9de891f223b34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd9de891f223b34c)]
    fn rust_bd9de891f223b34c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd9de891f223b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd9de891f223b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD9DE891F223B34C,
        GROUP_NAME,
        "count_rust_pattern_bd9de891f223b34c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd9de891f223b34c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd9de891f223b34c)]
    fn reference_bd9de891f223b34c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd9de891f223b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf812f0018c860d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF812F0018C860D8,
        GROUP_NAME,
        "count_rust_dataset_bf812f0018c860d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf812f0018c860d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf812f0018c860d8)]
    fn rust_bf812f0018c860d8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf812f0018c860d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf812f0018c860d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF812F0018C860D8,
        GROUP_NAME,
        "count_rust_dataset_bf812f0018c860d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf812f0018c860d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf812f0018c860d8)]
    fn reference_bf812f0018c860d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf812f0018c860d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c901cce455b388d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C901CCE455B388D5,
        GROUP_NAME,
        "count_rust_source_src_c901cce455b388d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c901cce455b388d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c901cce455b388d5)]
    fn rust_c901cce455b388d5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c901cce455b388d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c901cce455b388d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C901CCE455B388D5,
        GROUP_NAME,
        "count_rust_source_src_c901cce455b388d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c901cce455b388d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c901cce455b388d5)]
    fn reference_c901cce455b388d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c901cce455b388d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df9b4e46dc9fe495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF9B4E46DC9FE495,
        GROUP_NAME,
        "count_rust_model_dir_df9b4e46dc9fe495"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df9b4e46dc9fe495)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df9b4e46dc9fe495)]
    fn rust_df9b4e46dc9fe495(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df9b4e46dc9fe495"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df9b4e46dc9fe495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF9B4E46DC9FE495,
        GROUP_NAME,
        "count_rust_model_dir_df9b4e46dc9fe495"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df9b4e46dc9fe495)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df9b4e46dc9fe495)]
    fn reference_df9b4e46dc9fe495(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df9b4e46dc9fe495"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7a9bc3560566776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E7A9BC3560566776, GROUP_NAME, "count_rust_dax_n_e7a9bc3560566776")]
    #[bench::empty(args = (0usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7a9bc3560566776)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7a9bc3560566776)]
    fn rust_e7a9bc3560566776(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7a9bc3560566776"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7a9bc3560566776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7A9BC3560566776,
        GROUP_NAME,
        "count_rust_dax_n_e7a9bc3560566776"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7a9bc3560566776)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7a9bc3560566776)]
    fn reference_e7a9bc3560566776(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7a9bc3560566776"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f742837d294abe7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F742837D294ABE7E, GROUP_NAME, "count_rust_cs_f742837d294abe7e")]
    #[bench::empty(args = (0usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f742837d294abe7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f742837d294abe7e)]
    fn rust_f742837d294abe7e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f742837d294abe7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f742837d294abe7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F742837D294ABE7E,
        GROUP_NAME,
        "count_rust_cs_f742837d294abe7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f742837d294abe7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f742837d294abe7e)]
    fn reference_f742837d294abe7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f742837d294abe7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd0c95e80363ba69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD0C95E80363BA69,
        GROUP_NAME,
        "count_rust_total_elapsed_time_h_fd0c95e80363ba69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd0c95e80363ba69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd0c95e80363ba69)]
    fn rust_fd0c95e80363ba69(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd0c95e80363ba69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd0c95e80363ba69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD0C95E80363BA69,
        GROUP_NAME,
        "count_rust_total_elapsed_time_h_fd0c95e80363ba69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd0c95e80363ba69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd0c95e80363ba69)]
    fn reference_fd0c95e80363ba69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd0c95e80363ba69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f33eae47bb9877c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F33EAE47BB9877C8,
        GROUP_NAME,
        "count_python_arg_key_arg_key_f33eae47bb9877c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f33eae47bb9877c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f33eae47bb9877c8)]
    fn native_f33eae47bb9877c8(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f33eae47bb9877c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33eae47bb9877c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F33EAE47BB9877C8,
        GROUP_NAME,
        "count_rust_arg_key_arg_key_f33eae47bb9877c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33eae47bb9877c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33eae47bb9877c8)]
    fn rust_f33eae47bb9877c8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33eae47bb9877c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33eae47bb9877c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33EAE47BB9877C8,
        GROUP_NAME,
        "count_rust_arg_key_arg_key_f33eae47bb9877c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33eae47bb9877c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33eae47bb9877c8)]
    fn reference_f33eae47bb9877c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33eae47bb9877c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26306614bc8da550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26306614BC8DA550, GROUP_NAME, "count_rust_docs_26306614bc8da550")]
    #[bench::empty(args = (0usize), setup = setup_rust_26306614bc8da550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26306614bc8da550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26306614bc8da550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26306614bc8da550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26306614bc8da550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26306614bc8da550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26306614bc8da550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26306614bc8da550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26306614bc8da550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26306614bc8da550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26306614bc8da550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26306614bc8da550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26306614bc8da550)]
    fn rust_26306614bc8da550(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26306614bc8da550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26306614bc8da550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26306614BC8DA550,
        GROUP_NAME,
        "count_rust_docs_26306614bc8da550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26306614bc8da550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26306614bc8da550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26306614bc8da550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26306614bc8da550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26306614bc8da550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26306614bc8da550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26306614bc8da550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26306614bc8da550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26306614bc8da550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26306614bc8da550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26306614bc8da550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26306614bc8da550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26306614bc8da550)]
    fn reference_26306614bc8da550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26306614bc8da550"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a7ef81aa22c8c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A7EF81AA22C8C15,
        GROUP_NAME,
        "count_rust_authorization_basic_3a7ef81aa22c8c15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a7ef81aa22c8c15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a7ef81aa22c8c15)]
    fn rust_3a7ef81aa22c8c15(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a7ef81aa22c8c15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a7ef81aa22c8c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A7EF81AA22C8C15,
        GROUP_NAME,
        "count_rust_authorization_basic_3a7ef81aa22c8c15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a7ef81aa22c8c15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a7ef81aa22c8c15)]
    fn reference_3a7ef81aa22c8c15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a7ef81aa22c8c15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_304e7c901a93b220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_304E7C901A93B220, GROUP_NAME, "count_python_d_304e7c901a93b220")]
    #[bench::empty(args = (0usize), setup = setup_native_304e7c901a93b220)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_304e7c901a93b220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_304e7c901a93b220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_304e7c901a93b220)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_304e7c901a93b220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_304e7c901a93b220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_304e7c901a93b220)]
    #[bench::zero_run(args = (7usize), setup = setup_native_304e7c901a93b220)]
    #[bench::space_run(args = (8usize), setup = setup_native_304e7c901a93b220)]
    #[bench::newline_run(args = (9usize), setup = setup_native_304e7c901a93b220)]
    #[bench::alternating(args = (10usize), setup = setup_native_304e7c901a93b220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_304e7c901a93b220)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_304e7c901a93b220)]
    fn native_304e7c901a93b220(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_304e7c901a93b220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_304e7c901a93b220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_304E7C901A93B220, GROUP_NAME, "count_rust_d_304e7c901a93b220")]
    #[bench::empty(args = (0usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::space_run(args = (8usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::alternating(args = (10usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_304e7c901a93b220)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_304e7c901a93b220)]
    fn rust_304e7c901a93b220(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_304e7c901a93b220"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_304e7c901a93b220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_304E7C901A93B220,
        GROUP_NAME,
        "count_rust_d_304e7c901a93b220"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_304e7c901a93b220)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_304e7c901a93b220)]
    fn reference_304e7c901a93b220(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_304e7c901a93b220"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47702c7c03a7b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47702C7C03A7B403,
        GROUP_NAME,
        "count_python_ccm_recentlyusedapps_p_addit_47702c7c03a7b403"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::space_run(args = (8usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::alternating(args = (10usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47702c7c03a7b403)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47702c7c03a7b403)]
    fn native_47702c7c03a7b403(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47702c7c03a7b403"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47702c7c03a7b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47702C7C03A7B403,
        GROUP_NAME,
        "count_rust_ccm_recentlyusedapps_p_addit_47702c7c03a7b403"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47702c7c03a7b403)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47702c7c03a7b403)]
    fn rust_47702c7c03a7b403(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47702c7c03a7b403"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47702c7c03a7b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47702C7C03A7B403,
        GROUP_NAME,
        "count_rust_ccm_recentlyusedapps_p_addit_47702c7c03a7b403"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47702c7c03a7b403)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47702c7c03a7b403)]
    fn reference_47702c7c03a7b403(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47702c7c03a7b403"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c0f438a042acf43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C0F438A042ACF43,
        GROUP_NAME,
        "count_rust_include_includes_2c0f438a042acf43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c0f438a042acf43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c0f438a042acf43)]
    fn rust_2c0f438a042acf43(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c0f438a042acf43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c0f438a042acf43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C0F438A042ACF43,
        GROUP_NAME,
        "count_rust_include_includes_2c0f438a042acf43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c0f438a042acf43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c0f438a042acf43)]
    fn reference_2c0f438a042acf43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c0f438a042acf43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bbe746d3ecd8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BBE746D3ECD8720,
        GROUP_NAME,
        "count_python_order_d_w_3bbe746d3ecd8720"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bbe746d3ecd8720)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bbe746d3ecd8720)]
    fn native_3bbe746d3ecd8720(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bbe746d3ecd8720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bbe746d3ecd8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BBE746D3ECD8720,
        GROUP_NAME,
        "count_rust_order_d_w_3bbe746d3ecd8720"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bbe746d3ecd8720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bbe746d3ecd8720)]
    fn rust_3bbe746d3ecd8720(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bbe746d3ecd8720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bbe746d3ecd8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BBE746D3ECD8720,
        GROUP_NAME,
        "count_rust_order_d_w_3bbe746d3ecd8720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bbe746d3ecd8720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bbe746d3ecd8720)]
    fn reference_3bbe746d3ecd8720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bbe746d3ecd8720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_493f8fe64e743a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_493F8FE64E743A08,
        GROUP_NAME,
        "count_rust_tool_call_n_n_493f8fe64e743a08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_493f8fe64e743a08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_493f8fe64e743a08)]
    fn rust_493f8fe64e743a08(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_493f8fe64e743a08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_493f8fe64e743a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_493F8FE64E743A08,
        GROUP_NAME,
        "count_rust_tool_call_n_n_493f8fe64e743a08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_493f8fe64e743a08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_493f8fe64e743a08)]
    fn reference_493f8fe64e743a08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_493f8fe64e743a08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1678578286676905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1678578286676905,
        GROUP_NAME,
        "count_python_pattern_1678578286676905"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1678578286676905)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1678578286676905)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1678578286676905)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1678578286676905)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1678578286676905)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1678578286676905)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1678578286676905)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1678578286676905)]
    #[bench::space_run(args = (8usize), setup = setup_native_1678578286676905)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1678578286676905)]
    #[bench::alternating(args = (10usize), setup = setup_native_1678578286676905)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1678578286676905)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1678578286676905)]
    fn native_1678578286676905(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1678578286676905"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1678578286676905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1678578286676905,
        GROUP_NAME,
        "count_rust_pattern_1678578286676905"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1678578286676905)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1678578286676905)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1678578286676905)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1678578286676905)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1678578286676905)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1678578286676905)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1678578286676905)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1678578286676905)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1678578286676905)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1678578286676905)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1678578286676905)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1678578286676905)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1678578286676905)]
    fn rust_1678578286676905(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1678578286676905"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1678578286676905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1678578286676905,
        GROUP_NAME,
        "count_rust_pattern_1678578286676905"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1678578286676905)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1678578286676905)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1678578286676905)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1678578286676905)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1678578286676905)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1678578286676905)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1678578286676905)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1678578286676905)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1678578286676905)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1678578286676905)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1678578286676905)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1678578286676905)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1678578286676905)]
    fn reference_1678578286676905(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1678578286676905"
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
                criterion::BenchmarkId::new(RUST_C9A2E7C48365BE31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9a2e7c48365be31(regime);
                    bencher.iter(|| rust_c9a2e7c48365be31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9A2E7C48365BE31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9a2e7c48365be31(regime);
                    bencher.iter(|| reference_c9a2e7c48365be31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA18716B9A15FBC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca18716b9a15fbc4(regime);
                    bencher.iter(|| native_ca18716b9a15fbc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA18716B9A15FBC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca18716b9a15fbc4(regime);
                    bencher.iter(|| rust_ca18716b9a15fbc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA18716B9A15FBC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca18716b9a15fbc4(regime);
                    bencher.iter(|| reference_ca18716b9a15fbc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9036C47BDDB4797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9036c47bddb4797(regime);
                    bencher.iter(|| native_e9036c47bddb4797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9036C47BDDB4797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9036c47bddb4797(regime);
                    bencher.iter(|| rust_e9036c47bddb4797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9036C47BDDB4797.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9036c47bddb4797(regime);
                    bencher.iter(|| reference_e9036c47bddb4797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0A1A73A2B2311C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0a1a73a2b2311c3(regime);
                    bencher.iter(|| native_f0a1a73a2b2311c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0A1A73A2B2311C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0a1a73a2b2311c3(regime);
                    bencher.iter(|| rust_f0a1a73a2b2311c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0A1A73A2B2311C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0a1a73a2b2311c3(regime);
                    bencher.iter(|| reference_f0a1a73a2b2311c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DB0A350BE0D78CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3db0a350be0d78cc(regime);
                    bencher.iter(|| native_3db0a350be0d78cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB0A350BE0D78CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db0a350be0d78cc(regime);
                    bencher.iter(|| rust_3db0a350be0d78cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB0A350BE0D78CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db0a350be0d78cc(regime);
                    bencher.iter(|| reference_3db0a350be0d78cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3314DE8DEE51A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3314de8dee51a3e(regime);
                    bencher.iter(|| native_b3314de8dee51a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3314DE8DEE51A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3314de8dee51a3e(regime);
                    bencher.iter(|| rust_b3314de8dee51a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3314DE8DEE51A3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3314de8dee51a3e(regime);
                    bencher.iter(|| reference_b3314de8dee51a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73041BEF9C864DE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73041bef9c864de1(regime);
                    bencher.iter(|| native_73041bef9c864de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73041BEF9C864DE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73041bef9c864de1(regime);
                    bencher.iter(|| rust_73041bef9c864de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73041BEF9C864DE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73041bef9c864de1(regime);
                    bencher.iter(|| reference_73041bef9c864de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A14418BD1E3AE66C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a14418bd1e3ae66c(regime);
                    bencher.iter(|| rust_a14418bd1e3ae66c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A14418BD1E3AE66C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a14418bd1e3ae66c(regime);
                    bencher.iter(|| reference_a14418bd1e3ae66c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21B48D4DE8E369A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21b48d4de8e369a2(regime);
                    bencher.iter(|| native_21b48d4de8e369a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21B48D4DE8E369A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21b48d4de8e369a2(regime);
                    bencher.iter(|| rust_21b48d4de8e369a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21B48D4DE8E369A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21b48d4de8e369a2(regime);
                    bencher.iter(|| reference_21b48d4de8e369a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B753A3CF5289FB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b753a3cf5289fb43(regime);
                    bencher.iter(|| native_b753a3cf5289fb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B753A3CF5289FB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b753a3cf5289fb43(regime);
                    bencher.iter(|| rust_b753a3cf5289fb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B753A3CF5289FB43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b753a3cf5289fb43(regime);
                    bencher.iter(|| reference_b753a3cf5289fb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F69343AD6BAC130A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f69343ad6bac130a(regime);
                    bencher.iter(|| native_f69343ad6bac130a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F69343AD6BAC130A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f69343ad6bac130a(regime);
                    bencher.iter(|| rust_f69343ad6bac130a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F69343AD6BAC130A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f69343ad6bac130a(regime);
                    bencher.iter(|| reference_f69343ad6bac130a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B12B4578828128A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b12b4578828128a(regime);
                    bencher.iter(|| native_0b12b4578828128a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B12B4578828128A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b12b4578828128a(regime);
                    bencher.iter(|| rust_0b12b4578828128a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B12B4578828128A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b12b4578828128a(regime);
                    bencher.iter(|| reference_0b12b4578828128a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FA05BCBE7A36AD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fa05bcbe7a36ad1(regime);
                    bencher.iter(|| rust_2fa05bcbe7a36ad1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FA05BCBE7A36AD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fa05bcbe7a36ad1(regime);
                    bencher.iter(|| reference_2fa05bcbe7a36ad1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42090E84FD0379ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42090e84fd0379ed(regime);
                    bencher.iter(|| rust_42090e84fd0379ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42090E84FD0379ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42090e84fd0379ed(regime);
                    bencher.iter(|| reference_42090e84fd0379ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F2234DC019485CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f2234dc019485ca(regime);
                    bencher.iter(|| rust_4f2234dc019485ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F2234DC019485CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f2234dc019485ca(regime);
                    bencher.iter(|| reference_4f2234dc019485ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98BD0DA733366EC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98bd0da733366ec9(regime);
                    bencher.iter(|| rust_98bd0da733366ec9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98BD0DA733366EC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98bd0da733366ec9(regime);
                    bencher.iter(|| reference_98bd0da733366ec9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD9DE891F223B34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd9de891f223b34c(regime);
                    bencher.iter(|| native_bd9de891f223b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD9DE891F223B34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd9de891f223b34c(regime);
                    bencher.iter(|| rust_bd9de891f223b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD9DE891F223B34C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd9de891f223b34c(regime);
                    bencher.iter(|| reference_bd9de891f223b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF812F0018C860D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf812f0018c860d8(regime);
                    bencher.iter(|| rust_bf812f0018c860d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF812F0018C860D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf812f0018c860d8(regime);
                    bencher.iter(|| reference_bf812f0018c860d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C901CCE455B388D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c901cce455b388d5(regime);
                    bencher.iter(|| rust_c901cce455b388d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C901CCE455B388D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c901cce455b388d5(regime);
                    bencher.iter(|| reference_c901cce455b388d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF9B4E46DC9FE495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df9b4e46dc9fe495(regime);
                    bencher.iter(|| rust_df9b4e46dc9fe495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF9B4E46DC9FE495.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df9b4e46dc9fe495(regime);
                    bencher.iter(|| reference_df9b4e46dc9fe495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7A9BC3560566776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7a9bc3560566776(regime);
                    bencher.iter(|| rust_e7a9bc3560566776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7A9BC3560566776.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7a9bc3560566776(regime);
                    bencher.iter(|| reference_e7a9bc3560566776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F742837D294ABE7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f742837d294abe7e(regime);
                    bencher.iter(|| rust_f742837d294abe7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F742837D294ABE7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f742837d294abe7e(regime);
                    bencher.iter(|| reference_f742837d294abe7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD0C95E80363BA69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd0c95e80363ba69(regime);
                    bencher.iter(|| rust_fd0c95e80363ba69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD0C95E80363BA69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd0c95e80363ba69(regime);
                    bencher.iter(|| reference_fd0c95e80363ba69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F33EAE47BB9877C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f33eae47bb9877c8(regime);
                    bencher.iter(|| native_f33eae47bb9877c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33EAE47BB9877C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33eae47bb9877c8(regime);
                    bencher.iter(|| rust_f33eae47bb9877c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33EAE47BB9877C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33eae47bb9877c8(regime);
                    bencher.iter(|| reference_f33eae47bb9877c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26306614BC8DA550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26306614bc8da550(regime);
                    bencher.iter(|| rust_26306614bc8da550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26306614BC8DA550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26306614bc8da550(regime);
                    bencher.iter(|| reference_26306614bc8da550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A7EF81AA22C8C15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a7ef81aa22c8c15(regime);
                    bencher.iter(|| rust_3a7ef81aa22c8c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A7EF81AA22C8C15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a7ef81aa22c8c15(regime);
                    bencher.iter(|| reference_3a7ef81aa22c8c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_304E7C901A93B220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_304e7c901a93b220(regime);
                    bencher.iter(|| native_304e7c901a93b220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_304E7C901A93B220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_304e7c901a93b220(regime);
                    bencher.iter(|| rust_304e7c901a93b220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_304E7C901A93B220.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_304e7c901a93b220(regime);
                    bencher.iter(|| reference_304e7c901a93b220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47702C7C03A7B403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47702c7c03a7b403(regime);
                    bencher.iter(|| native_47702c7c03a7b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47702C7C03A7B403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47702c7c03a7b403(regime);
                    bencher.iter(|| rust_47702c7c03a7b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47702C7C03A7B403.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47702c7c03a7b403(regime);
                    bencher.iter(|| reference_47702c7c03a7b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C0F438A042ACF43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c0f438a042acf43(regime);
                    bencher.iter(|| rust_2c0f438a042acf43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C0F438A042ACF43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c0f438a042acf43(regime);
                    bencher.iter(|| reference_2c0f438a042acf43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BBE746D3ECD8720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bbe746d3ecd8720(regime);
                    bencher.iter(|| native_3bbe746d3ecd8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BBE746D3ECD8720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bbe746d3ecd8720(regime);
                    bencher.iter(|| rust_3bbe746d3ecd8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BBE746D3ECD8720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bbe746d3ecd8720(regime);
                    bencher.iter(|| reference_3bbe746d3ecd8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_493F8FE64E743A08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_493f8fe64e743a08(regime);
                    bencher.iter(|| rust_493f8fe64e743a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_493F8FE64E743A08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_493f8fe64e743a08(regime);
                    bencher.iter(|| reference_493f8fe64e743a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1678578286676905.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1678578286676905(regime);
                    bencher.iter(|| native_1678578286676905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1678578286676905.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1678578286676905(regime);
                    bencher.iter(|| rust_1678578286676905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1678578286676905.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1678578286676905(regime);
                    bencher.iter(|| reference_1678578286676905(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C9A2E7C48365BE31 , REFERENCE_C9A2E7C48365BE31 , NATIVE_CA18716B9A15FBC4 , RUST_CA18716B9A15FBC4 , REFERENCE_CA18716B9A15FBC4 , NATIVE_E9036C47BDDB4797 , RUST_E9036C47BDDB4797 , REFERENCE_E9036C47BDDB4797 , NATIVE_F0A1A73A2B2311C3 , RUST_F0A1A73A2B2311C3 , REFERENCE_F0A1A73A2B2311C3 , NATIVE_3DB0A350BE0D78CC , RUST_3DB0A350BE0D78CC , REFERENCE_3DB0A350BE0D78CC , NATIVE_B3314DE8DEE51A3E , RUST_B3314DE8DEE51A3E , REFERENCE_B3314DE8DEE51A3E , NATIVE_73041BEF9C864DE1 , RUST_73041BEF9C864DE1 , REFERENCE_73041BEF9C864DE1 , RUST_A14418BD1E3AE66C , REFERENCE_A14418BD1E3AE66C , NATIVE_21B48D4DE8E369A2 , RUST_21B48D4DE8E369A2 , REFERENCE_21B48D4DE8E369A2 , NATIVE_B753A3CF5289FB43 , RUST_B753A3CF5289FB43 , REFERENCE_B753A3CF5289FB43 , NATIVE_F69343AD6BAC130A , RUST_F69343AD6BAC130A , REFERENCE_F69343AD6BAC130A , NATIVE_0B12B4578828128A , RUST_0B12B4578828128A , REFERENCE_0B12B4578828128A , RUST_2FA05BCBE7A36AD1 , REFERENCE_2FA05BCBE7A36AD1 , RUST_42090E84FD0379ED , REFERENCE_42090E84FD0379ED , RUST_4F2234DC019485CA , REFERENCE_4F2234DC019485CA , RUST_98BD0DA733366EC9 , REFERENCE_98BD0DA733366EC9 , NATIVE_BD9DE891F223B34C , RUST_BD9DE891F223B34C , REFERENCE_BD9DE891F223B34C , RUST_BF812F0018C860D8 , REFERENCE_BF812F0018C860D8 , RUST_C901CCE455B388D5 , REFERENCE_C901CCE455B388D5 , RUST_DF9B4E46DC9FE495 , REFERENCE_DF9B4E46DC9FE495 , RUST_E7A9BC3560566776 , REFERENCE_E7A9BC3560566776 , RUST_F742837D294ABE7E , REFERENCE_F742837D294ABE7E , RUST_FD0C95E80363BA69 , REFERENCE_FD0C95E80363BA69 , NATIVE_F33EAE47BB9877C8 , RUST_F33EAE47BB9877C8 , REFERENCE_F33EAE47BB9877C8 , RUST_26306614BC8DA550 , REFERENCE_26306614BC8DA550 , RUST_3A7EF81AA22C8C15 , REFERENCE_3A7EF81AA22C8C15 , NATIVE_304E7C901A93B220 , RUST_304E7C901A93B220 , REFERENCE_304E7C901A93B220 , NATIVE_47702C7C03A7B403 , RUST_47702C7C03A7B403 , REFERENCE_47702C7C03A7B403 , RUST_2C0F438A042ACF43 , REFERENCE_2C0F438A042ACF43 , NATIVE_3BBE746D3ECD8720 , RUST_3BBE746D3ECD8720 , REFERENCE_3BBE746D3ECD8720 , RUST_493F8FE64E743A08 , REFERENCE_493F8FE64E743A08 , NATIVE_1678578286676905 , RUST_1678578286676905 , REFERENCE_1678578286676905] , } , } ,);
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
