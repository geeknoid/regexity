//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_004";
regexity::regex!(
    Native0,
    "/iotSecuritySolutions/(?<iotSolutionName>.*?)/",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "/iotSecuritySolutions/(?<iotSolutionName>.*?)/",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "regulatoryComplianceAssessments/(?<AssessmentName>.*?)/",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "regulatoryComplianceAssessments/(?<AssessmentName>.*?)/",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "regulatoryComplianceControls/(?<ControlName>.*?)/",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "regulatoryComplianceControls/(?<ControlName>.*?)/",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "/subscriptions/(?<subscriptionId>.*?)/",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "/subscriptions/(?<subscriptionId>.*?)/",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "/iotHubs/(?<iotHubName>.*?)/", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "/iotHubs/(?<iotHubName>.*?)/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "/resourceGroups/(?<RG>.*?)/", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "/resourceGroups/(?<RG>.*?)/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "regulatoryComplianceStandards/(?<StandardName>.*?)/",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "regulatoryComplianceStandards/(?<StandardName>.*?)/",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "assessments/(?<AssessmentName>.*?)/",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "assessments/(?<AssessmentName>.*?)/", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "/locations/(?<Location>.*?)/", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "/locations/(?<Location>.*?)/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "ProjectSection\\((.*?)\\) = \\w*(.*?)EndProjectSection",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "ProjectSection\\((.*?)\\) = \\w*(.*?)EndProjectSection",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "GlobalSection\\((.*?)\\) = \\w*(.*?)EndGlobalSection",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "GlobalSection\\((.*?)\\) = \\w*(.*?)EndGlobalSection",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "/(?<pattern>.*)/(?<modifiers>[a-z]*)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "/(?<pattern>.*)/(?<modifiers>[a-z]*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbRoleDefinitions/(?<MongoDBRoleDefinitionId>.*)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbRoleDefinitions/(?<MongoDBRoleDefinitionId>.*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleDefinitions/(?<RoleDefinitionId>.*)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleDefinitions/(?<RoleDefinitionId>.*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleAssignments/(?<RoleAssignmentId>.*)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleAssignments/(?<RoleAssignmentId>.*)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleAssignments/(?<RoleAssignmentId>.*)",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleAssignments/(?<RoleAssignmentId>.*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleDefinitions/(?<RoleDefinitionId>.*)",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleDefinitions/(?<RoleDefinitionId>.*)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbUserDefinitions/(?<MongoDBUserDefinitionId>.*)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbUserDefinitions/(?<MongoDBUserDefinitionId>.*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "Global(.*)EndGlobal", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Global(.*)EndGlobal", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "url\\('(?<poster>.*)'\\);", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "url\\('(?<poster>.*)'\\);", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Nullable<([\\S]*)>", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Nullable<([\\S]*)>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "var link_out = \"(.*)\"", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "var link_out = \"(.*)\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\/\\*\\*.+?\\*\\*\\/", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\/\\*\\*.+?\\*\\*\\/", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "#I\\s+(@?\"*(?<literal>[^\"]*)\"?)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "#I\\s+(@?\"*(?<literal>[^\"]*)\"?)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "&api-version=[^&]+", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "&api-version=[^&]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\{\\d+[}:]", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\{\\d+[}:]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\?api-version=[^&]+[&]*", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\?api-version=[^&]+[&]*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\[FINAL.+\\](?<final_answer>.+)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\[FINAL.+\\](?<final_answer>.+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "/subscriptions/[^/]+/resourcegroups/([^?/]+)\\?api-version",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "/subscriptions/[^/]+/resourcegroups/([^?/]+)\\?api-version",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "MSBuild_CoordinatorTrace_PID_\\d+\\.txt",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "MSBuild_CoordinatorTrace_PID_\\d+\\.txt",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "MSBuild_CommTrace_PID_\\d+\\.txt",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "MSBuild_CommTrace_PID_\\d+\\.txt", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, " \\[.+\\]", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, " \\[.+\\]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3637usize,
        id: "20d816c391c48613",
        pattern: "/iotSecuritySolutions/(?<iotSolutionName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 13694usize,
        id: "4ef233a16d62ed69",
        pattern: "regulatoryComplianceAssessments/(?<AssessmentName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 13695usize,
        id: "5e429ffa4ca67667",
        pattern: "regulatoryComplianceControls/(?<ControlName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 3660usize,
        id: "6e70914451d4d8b7",
        pattern: "/subscriptions/(?<subscriptionId>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 3636usize,
        id: "9338853ee3fb7ee1",
        pattern: "/iotHubs/(?<iotHubName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 3649usize,
        id: "a0a1e6643e6f07be",
        pattern: "/resourceGroups/(?<RG>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 13696usize,
        id: "a2dbc57d03343deb",
        pattern: "regulatoryComplianceStandards/(?<StandardName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 13082usize,
        id: "b7f07af4684a9f82",
        pattern: "assessments/(?<AssessmentName>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 3639usize,
        id: "fd8f184b6346780e",
        pattern: "/locations/(?<Location>.*?)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
        dialect: "dotnet",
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
        index: 5087usize,
        id: "d1ecce5209617e27",
        pattern: "ProjectSection\\((.*?)\\) = \\w*(.*?)EndProjectSection",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
        dialect: "dotnet",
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
        index: 4864usize,
        id: "dfcb88912922c70f",
        pattern: "GlobalSection\\((.*?)\\) = \\w*(.*?)EndGlobalSection",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
        dialect: "dotnet",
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
        index: 3570usize,
        id: "ec9d444304bfeee7",
        pattern: "/(?<pattern>.*)/(?<modifiers>[a-z]*)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Profiles/Releases/PerlRegexFactory.cs",
        dialect: "dotnet",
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
        index: 3654usize,
        id: "17bbf2186c0b12ad",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbRoleDefinitions/(?<MongoDBRoleDefinitionId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/MongoRoleHelper.cs",
        dialect: "dotnet",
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
        index: 3659usize,
        id: "675e87109378c61d",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleDefinitions/(?<RoleDefinitionId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/TableRoleHelper.cs",
        dialect: "dotnet",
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
        index: 3656usize,
        id: "84c9a0df52235cf1",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleAssignments/(?<RoleAssignmentId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/RoleHelper.cs",
        dialect: "dotnet",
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
        index: 3658usize,
        id: "8b7de3fb6a2bee59",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/tableRoleAssignments/(?<RoleAssignmentId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/TableRoleHelper.cs",
        dialect: "dotnet",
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
        index: 3657usize,
        id: "96139f87795d8b55",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/sqlRoleDefinitions/(?<RoleDefinitionId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/RoleHelper.cs",
        dialect: "dotnet",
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
        index: 3655usize,
        id: "f693127c1b1abecd",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/mongodbUserDefinitions/(?<MongoDBUserDefinitionId>.*)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/MongoRoleHelper.cs",
        dialect: "dotnet",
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
        index: 4863usize,
        id: "1c31a1ab1c103499",
        pattern: "Global(.*)EndGlobal",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
        dialect: "dotnet",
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
        index: 13848usize,
        id: "3c12a703b1aea6b1",
        pattern: "url\\('(?<poster>.*)'\\);",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Shazbat.cs",
        dialect: "dotnet",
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
        index: 5030usize,
        id: "d9201e4444fd9960",
        pattern: "Nullable<([\\S]*)>",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/TypeExtensions.cs",
        dialect: "dotnet",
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
        index: 13876usize,
        id: "e0011d54ae2e5e0f",
        pattern: "var link_out = \"(.*)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
        dialect: "dotnet",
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
        index: 6858usize,
        id: "648da1e59579ccd9",
        pattern: "\\/\\*\\*.+?\\*\\*\\/",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Datastore/SqlBuilder.cs",
        dialect: "dotnet",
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
        index: 325usize,
        id: "e46934fcfc8efcef",
        pattern: "#I\\s+(@?\"*(?<literal>[^\"]*)\"?)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/vsintegration/src/FSharp.Editor/Completion/HashDirectiveCompletionProvider.fs",
        dialect: "dotnet",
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
        index: 457usize,
        id: "21f3e53516fd1452",
        pattern: "&api-version=[^&]+",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/TestFx/Recorder/PermissiveRecordMatcherWithApiExclusion.cs",
        dialect: "dotnet",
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
        index: 8496usize,
        id: "5239c00f74ec707c",
        pattern: "\\{\\d+[}:]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/Portable/Diagnostic/DiagnosticInfo.cs",
        dialect: "dotnet",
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
        index: 6936usize,
        id: "0bb269da73d83703",
        pattern: "\\?api-version=[^&]+[&]*",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/TestFx/Recorder/PermissiveRecordMatcherWithApiExclusion.cs",
        dialect: "dotnet",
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
        index: 7385usize,
        id: "a26ec588445f08f8",
        pattern: "\\[FINAL.+\\](?<final_answer>.+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Experimental/Orchestration.Flow/Execution/FlowExecutor.cs",
        dialect: "dotnet",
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
        index: 3661usize,
        id: "f6dbd7d57c7d3ccd",
        pattern: "/subscriptions/[^/]+/resourcegroups/([^?/]+)\\?api-version",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/common/ManagementTestShared/Current/ResourceGroupCleanupPolicy.cs",
        dialect: "dotnet",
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
        index: 4958usize,
        id: "0082582c18c3bf53",
        pattern: "MSBuild_CoordinatorTrace_PID_\\d+\\.txt",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/UnitTests.Shared/TestEnvironment.cs",
        dialect: "dotnet",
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
        index: 4957usize,
        id: "0379753e51aeda7d",
        pattern: "MSBuild_CommTrace_PID_\\d+\\.txt",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/UnitTests.Shared/TestEnvironment.cs",
        dialect: "dotnet",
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
        index: 208usize,
        id: "35dc102720323536",
        pattern: " \\[.+\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/EraiRaws.cs",
        dialect: "dotnet",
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
    fn setup_rust_20d816c391c48613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20D816C391C48613,
        GROUP_NAME,
        "count_rust_iotsecuritysolutions_iotsolu_20d816c391c48613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20d816c391c48613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20d816c391c48613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20d816c391c48613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20d816c391c48613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20d816c391c48613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20d816c391c48613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20d816c391c48613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20d816c391c48613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20d816c391c48613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20d816c391c48613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20d816c391c48613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20d816c391c48613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20d816c391c48613)]
    fn rust_20d816c391c48613(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20d816c391c48613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20d816c391c48613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20D816C391C48613,
        GROUP_NAME,
        "count_rust_iotsecuritysolutions_iotsolu_20d816c391c48613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20d816c391c48613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20d816c391c48613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20d816c391c48613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20d816c391c48613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20d816c391c48613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20d816c391c48613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20d816c391c48613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20d816c391c48613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20d816c391c48613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20d816c391c48613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20d816c391c48613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20d816c391c48613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20d816c391c48613)]
    fn reference_20d816c391c48613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20d816c391c48613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ef233a16d62ed69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EF233A16D62ED69,
        GROUP_NAME,
        "count_rust_regulatorycomplianceassessme_4ef233a16d62ed69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ef233a16d62ed69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ef233a16d62ed69)]
    fn rust_4ef233a16d62ed69(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ef233a16d62ed69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ef233a16d62ed69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EF233A16D62ED69,
        GROUP_NAME,
        "count_rust_regulatorycomplianceassessme_4ef233a16d62ed69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ef233a16d62ed69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ef233a16d62ed69)]
    fn reference_4ef233a16d62ed69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ef233a16d62ed69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e429ffa4ca67667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E429FFA4CA67667,
        GROUP_NAME,
        "count_rust_regulatorycompliancecontrols_5e429ffa4ca67667"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e429ffa4ca67667)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e429ffa4ca67667)]
    fn rust_5e429ffa4ca67667(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e429ffa4ca67667"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e429ffa4ca67667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E429FFA4CA67667,
        GROUP_NAME,
        "count_rust_regulatorycompliancecontrols_5e429ffa4ca67667"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e429ffa4ca67667)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e429ffa4ca67667)]
    fn reference_5e429ffa4ca67667(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e429ffa4ca67667"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e70914451d4d8b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E70914451D4D8B7,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_6e70914451d4d8b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e70914451d4d8b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e70914451d4d8b7)]
    fn rust_6e70914451d4d8b7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e70914451d4d8b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e70914451d4d8b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E70914451D4D8B7,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_6e70914451d4d8b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e70914451d4d8b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e70914451d4d8b7)]
    fn reference_6e70914451d4d8b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e70914451d4d8b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9338853ee3fb7ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9338853EE3FB7EE1,
        GROUP_NAME,
        "count_rust_iothubs_iothubname_9338853ee3fb7ee1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9338853ee3fb7ee1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9338853ee3fb7ee1)]
    fn rust_9338853ee3fb7ee1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9338853ee3fb7ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9338853ee3fb7ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9338853EE3FB7EE1,
        GROUP_NAME,
        "count_rust_iothubs_iothubname_9338853ee3fb7ee1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9338853ee3fb7ee1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9338853ee3fb7ee1)]
    fn reference_9338853ee3fb7ee1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9338853ee3fb7ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0a1e6643e6f07be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0A1E6643E6F07BE,
        GROUP_NAME,
        "count_rust_resourcegroups_rg_a0a1e6643e6f07be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0a1e6643e6f07be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0a1e6643e6f07be)]
    fn rust_a0a1e6643e6f07be(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0a1e6643e6f07be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0a1e6643e6f07be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0A1E6643E6F07BE,
        GROUP_NAME,
        "count_rust_resourcegroups_rg_a0a1e6643e6f07be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0a1e6643e6f07be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0a1e6643e6f07be)]
    fn reference_a0a1e6643e6f07be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0a1e6643e6f07be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2dbc57d03343deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2DBC57D03343DEB,
        GROUP_NAME,
        "count_rust_regulatorycompliancestandard_a2dbc57d03343deb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2dbc57d03343deb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2dbc57d03343deb)]
    fn rust_a2dbc57d03343deb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2dbc57d03343deb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2dbc57d03343deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2DBC57D03343DEB,
        GROUP_NAME,
        "count_rust_regulatorycompliancestandard_a2dbc57d03343deb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2dbc57d03343deb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2dbc57d03343deb)]
    fn reference_a2dbc57d03343deb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2dbc57d03343deb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7f07af4684a9f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7F07AF4684A9F82,
        GROUP_NAME,
        "count_rust_assessments_assessmentname_b7f07af4684a9f82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7f07af4684a9f82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7f07af4684a9f82)]
    fn rust_b7f07af4684a9f82(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7f07af4684a9f82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7f07af4684a9f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7F07AF4684A9F82,
        GROUP_NAME,
        "count_rust_assessments_assessmentname_b7f07af4684a9f82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7f07af4684a9f82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7f07af4684a9f82)]
    fn reference_b7f07af4684a9f82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7f07af4684a9f82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd8f184b6346780e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD8F184B6346780E,
        GROUP_NAME,
        "count_rust_locations_location_fd8f184b6346780e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd8f184b6346780e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd8f184b6346780e)]
    fn rust_fd8f184b6346780e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd8f184b6346780e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd8f184b6346780e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD8F184B6346780E,
        GROUP_NAME,
        "count_rust_locations_location_fd8f184b6346780e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd8f184b6346780e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd8f184b6346780e)]
    fn reference_fd8f184b6346780e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd8f184b6346780e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1ecce5209617e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1ECCE5209617E27,
        GROUP_NAME,
        "count_dotnet_projectsection_w_endprojects_d1ecce5209617e27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1ecce5209617e27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1ecce5209617e27)]
    fn native_d1ecce5209617e27(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1ecce5209617e27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1ecce5209617e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1ECCE5209617E27,
        GROUP_NAME,
        "count_rust_projectsection_w_endprojects_d1ecce5209617e27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1ecce5209617e27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1ecce5209617e27)]
    fn rust_d1ecce5209617e27(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1ecce5209617e27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1ecce5209617e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1ECCE5209617E27,
        GROUP_NAME,
        "count_rust_projectsection_w_endprojects_d1ecce5209617e27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1ecce5209617e27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1ecce5209617e27)]
    fn reference_d1ecce5209617e27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1ecce5209617e27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfcb88912922c70f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFCB88912922C70F,
        GROUP_NAME,
        "count_dotnet_globalsection_w_endglobalsec_dfcb88912922c70f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfcb88912922c70f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfcb88912922c70f)]
    fn native_dfcb88912922c70f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfcb88912922c70f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfcb88912922c70f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFCB88912922C70F,
        GROUP_NAME,
        "count_rust_globalsection_w_endglobalsec_dfcb88912922c70f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfcb88912922c70f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfcb88912922c70f)]
    fn rust_dfcb88912922c70f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfcb88912922c70f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfcb88912922c70f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFCB88912922C70F,
        GROUP_NAME,
        "count_rust_globalsection_w_endglobalsec_dfcb88912922c70f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfcb88912922c70f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfcb88912922c70f)]
    fn reference_dfcb88912922c70f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfcb88912922c70f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec9d444304bfeee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC9D444304BFEEE7,
        GROUP_NAME,
        "count_dotnet_pattern_modifiers_a_z_ec9d444304bfeee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec9d444304bfeee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec9d444304bfeee7)]
    fn native_ec9d444304bfeee7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec9d444304bfeee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec9d444304bfeee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC9D444304BFEEE7,
        GROUP_NAME,
        "count_rust_pattern_modifiers_a_z_ec9d444304bfeee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9d444304bfeee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9d444304bfeee7)]
    fn rust_ec9d444304bfeee7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9d444304bfeee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9d444304bfeee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9D444304BFEEE7,
        GROUP_NAME,
        "count_rust_pattern_modifiers_a_z_ec9d444304bfeee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9d444304bfeee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9d444304bfeee7)]
    fn reference_ec9d444304bfeee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9d444304bfeee7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17bbf2186c0b12ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17BBF2186C0B12AD,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_17bbf2186c0b12ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17bbf2186c0b12ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17bbf2186c0b12ad)]
    fn native_17bbf2186c0b12ad(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17bbf2186c0b12ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17bbf2186c0b12ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17BBF2186C0B12AD,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_17bbf2186c0b12ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17bbf2186c0b12ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17bbf2186c0b12ad)]
    fn rust_17bbf2186c0b12ad(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17bbf2186c0b12ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17bbf2186c0b12ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17BBF2186C0B12AD,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_17bbf2186c0b12ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17bbf2186c0b12ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17bbf2186c0b12ad)]
    fn reference_17bbf2186c0b12ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17bbf2186c0b12ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_675e87109378c61d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_675E87109378C61D,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_675e87109378c61d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_675e87109378c61d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_675e87109378c61d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_675e87109378c61d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_675e87109378c61d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_675e87109378c61d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_675e87109378c61d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_675e87109378c61d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_675e87109378c61d)]
    #[bench::space_run(args = (8usize), setup = setup_native_675e87109378c61d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_675e87109378c61d)]
    #[bench::alternating(args = (10usize), setup = setup_native_675e87109378c61d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_675e87109378c61d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_675e87109378c61d)]
    fn native_675e87109378c61d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_675e87109378c61d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_675e87109378c61d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_675E87109378C61D,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_675e87109378c61d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_675e87109378c61d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_675e87109378c61d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_675e87109378c61d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_675e87109378c61d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_675e87109378c61d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_675e87109378c61d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_675e87109378c61d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_675e87109378c61d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_675e87109378c61d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_675e87109378c61d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_675e87109378c61d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_675e87109378c61d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_675e87109378c61d)]
    fn rust_675e87109378c61d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_675e87109378c61d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_675e87109378c61d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_675E87109378C61D,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_675e87109378c61d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_675e87109378c61d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_675e87109378c61d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_675e87109378c61d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_675e87109378c61d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_675e87109378c61d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_675e87109378c61d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_675e87109378c61d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_675e87109378c61d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_675e87109378c61d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_675e87109378c61d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_675e87109378c61d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_675e87109378c61d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_675e87109378c61d)]
    fn reference_675e87109378c61d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_675e87109378c61d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84c9a0df52235cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84C9A0DF52235CF1,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_84c9a0df52235cf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::space_run(args = (8usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::alternating(args = (10usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84c9a0df52235cf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84c9a0df52235cf1)]
    fn native_84c9a0df52235cf1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84c9a0df52235cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84c9a0df52235cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84C9A0DF52235CF1,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_84c9a0df52235cf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84c9a0df52235cf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84c9a0df52235cf1)]
    fn rust_84c9a0df52235cf1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84c9a0df52235cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84c9a0df52235cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84C9A0DF52235CF1,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_84c9a0df52235cf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84c9a0df52235cf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84c9a0df52235cf1)]
    fn reference_84c9a0df52235cf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84c9a0df52235cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b7de3fb6a2bee59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B7DE3FB6A2BEE59,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_8b7de3fb6a2bee59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b7de3fb6a2bee59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b7de3fb6a2bee59)]
    fn native_8b7de3fb6a2bee59(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b7de3fb6a2bee59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b7de3fb6a2bee59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B7DE3FB6A2BEE59,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_8b7de3fb6a2bee59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b7de3fb6a2bee59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b7de3fb6a2bee59)]
    fn rust_8b7de3fb6a2bee59(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b7de3fb6a2bee59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b7de3fb6a2bee59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B7DE3FB6A2BEE59,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_8b7de3fb6a2bee59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b7de3fb6a2bee59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b7de3fb6a2bee59)]
    fn reference_8b7de3fb6a2bee59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b7de3fb6a2bee59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96139f87795d8b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96139F87795D8B55,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_96139f87795d8b55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96139f87795d8b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96139f87795d8b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96139f87795d8b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96139f87795d8b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96139f87795d8b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96139f87795d8b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96139f87795d8b55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96139f87795d8b55)]
    #[bench::space_run(args = (8usize), setup = setup_native_96139f87795d8b55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96139f87795d8b55)]
    #[bench::alternating(args = (10usize), setup = setup_native_96139f87795d8b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96139f87795d8b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96139f87795d8b55)]
    fn native_96139f87795d8b55(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96139f87795d8b55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96139f87795d8b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96139F87795D8B55,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_96139f87795d8b55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96139f87795d8b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96139f87795d8b55)]
    fn rust_96139f87795d8b55(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96139f87795d8b55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96139f87795d8b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96139F87795D8B55,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_96139f87795d8b55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96139f87795d8b55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96139f87795d8b55)]
    fn reference_96139f87795d8b55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96139f87795d8b55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f693127c1b1abecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F693127C1B1ABECD,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscription_r_f693127c1b1abecd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::space_run(args = (8usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::alternating(args = (10usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f693127c1b1abecd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f693127c1b1abecd)]
    fn native_f693127c1b1abecd(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f693127c1b1abecd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f693127c1b1abecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F693127C1B1ABECD,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_f693127c1b1abecd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f693127c1b1abecd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f693127c1b1abecd)]
    fn rust_f693127c1b1abecd(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f693127c1b1abecd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f693127c1b1abecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F693127C1B1ABECD,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_f693127c1b1abecd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f693127c1b1abecd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f693127c1b1abecd)]
    fn reference_f693127c1b1abecd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f693127c1b1abecd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c31a1ab1c103499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C31A1AB1C103499,
        GROUP_NAME,
        "count_rust_global_endglobal_1c31a1ab1c103499"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c31a1ab1c103499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c31a1ab1c103499)]
    fn rust_1c31a1ab1c103499(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c31a1ab1c103499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c31a1ab1c103499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C31A1AB1C103499,
        GROUP_NAME,
        "count_rust_global_endglobal_1c31a1ab1c103499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c31a1ab1c103499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c31a1ab1c103499)]
    fn reference_1c31a1ab1c103499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c31a1ab1c103499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c12a703b1aea6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C12A703B1AEA6B1,
        GROUP_NAME,
        "count_rust_url_poster_3c12a703b1aea6b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c12a703b1aea6b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c12a703b1aea6b1)]
    fn rust_3c12a703b1aea6b1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c12a703b1aea6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c12a703b1aea6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C12A703B1AEA6B1,
        GROUP_NAME,
        "count_rust_url_poster_3c12a703b1aea6b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c12a703b1aea6b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c12a703b1aea6b1)]
    fn reference_3c12a703b1aea6b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c12a703b1aea6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9201e4444fd9960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9201E4444FD9960,
        GROUP_NAME,
        "count_rust_nullable_s_d9201e4444fd9960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9201e4444fd9960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9201e4444fd9960)]
    fn rust_d9201e4444fd9960(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9201e4444fd9960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9201e4444fd9960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9201E4444FD9960,
        GROUP_NAME,
        "count_rust_nullable_s_d9201e4444fd9960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9201e4444fd9960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9201e4444fd9960)]
    fn reference_d9201e4444fd9960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9201e4444fd9960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0011d54ae2e5e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0011D54AE2E5E0F,
        GROUP_NAME,
        "count_rust_var_link_out_e0011d54ae2e5e0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0011d54ae2e5e0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0011d54ae2e5e0f)]
    fn rust_e0011d54ae2e5e0f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0011d54ae2e5e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0011d54ae2e5e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0011D54AE2E5E0F,
        GROUP_NAME,
        "count_rust_var_link_out_e0011d54ae2e5e0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0011d54ae2e5e0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0011d54ae2e5e0f)]
    fn reference_e0011d54ae2e5e0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0011d54ae2e5e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_648da1e59579ccd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_648DA1E59579CCD9,
        GROUP_NAME,
        "count_rust_pattern_648da1e59579ccd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_648da1e59579ccd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_648da1e59579ccd9)]
    fn rust_648da1e59579ccd9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_648da1e59579ccd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_648da1e59579ccd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_648DA1E59579CCD9,
        GROUP_NAME,
        "count_rust_pattern_648da1e59579ccd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_648da1e59579ccd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_648da1e59579ccd9)]
    fn reference_648da1e59579ccd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_648da1e59579ccd9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e46934fcfc8efcef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E46934FCFC8EFCEF,
        GROUP_NAME,
        "count_dotnet_i_s_literal_e46934fcfc8efcef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::space_run(args = (8usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::alternating(args = (10usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e46934fcfc8efcef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e46934fcfc8efcef)]
    fn native_e46934fcfc8efcef(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e46934fcfc8efcef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e46934fcfc8efcef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E46934FCFC8EFCEF,
        GROUP_NAME,
        "count_rust_i_s_literal_e46934fcfc8efcef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e46934fcfc8efcef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e46934fcfc8efcef)]
    fn rust_e46934fcfc8efcef(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e46934fcfc8efcef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e46934fcfc8efcef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E46934FCFC8EFCEF,
        GROUP_NAME,
        "count_rust_i_s_literal_e46934fcfc8efcef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e46934fcfc8efcef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e46934fcfc8efcef)]
    fn reference_e46934fcfc8efcef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e46934fcfc8efcef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21f3e53516fd1452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21F3E53516FD1452,
        GROUP_NAME,
        "count_rust_api_version_21f3e53516fd1452"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21f3e53516fd1452)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21f3e53516fd1452)]
    fn rust_21f3e53516fd1452(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21f3e53516fd1452"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21f3e53516fd1452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21F3E53516FD1452,
        GROUP_NAME,
        "count_rust_api_version_21f3e53516fd1452"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21f3e53516fd1452)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21f3e53516fd1452)]
    fn reference_21f3e53516fd1452(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21f3e53516fd1452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5239c00f74ec707c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5239C00F74EC707C, GROUP_NAME, "count_rust_d_5239c00f74ec707c")]
    #[bench::empty(args = (0usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5239c00f74ec707c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5239c00f74ec707c)]
    fn rust_5239c00f74ec707c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5239c00f74ec707c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5239c00f74ec707c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5239C00F74EC707C,
        GROUP_NAME,
        "count_rust_d_5239c00f74ec707c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5239c00f74ec707c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5239c00f74ec707c)]
    fn reference_5239c00f74ec707c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5239c00f74ec707c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bb269da73d83703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BB269DA73D83703,
        GROUP_NAME,
        "count_rust_api_version_0bb269da73d83703"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bb269da73d83703)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bb269da73d83703)]
    fn rust_0bb269da73d83703(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bb269da73d83703"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bb269da73d83703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BB269DA73D83703,
        GROUP_NAME,
        "count_rust_api_version_0bb269da73d83703"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bb269da73d83703)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bb269da73d83703)]
    fn reference_0bb269da73d83703(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bb269da73d83703"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a26ec588445f08f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A26EC588445F08F8,
        GROUP_NAME,
        "count_rust_final_final_answer_a26ec588445f08f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a26ec588445f08f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a26ec588445f08f8)]
    fn rust_a26ec588445f08f8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a26ec588445f08f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a26ec588445f08f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A26EC588445F08F8,
        GROUP_NAME,
        "count_rust_final_final_answer_a26ec588445f08f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a26ec588445f08f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a26ec588445f08f8)]
    fn reference_a26ec588445f08f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a26ec588445f08f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6dbd7d57c7d3ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6DBD7D57C7D3CCD,
        GROUP_NAME,
        "count_rust_subscriptions_resourcegroups_f6dbd7d57c7d3ccd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6dbd7d57c7d3ccd)]
    fn rust_f6dbd7d57c7d3ccd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6dbd7d57c7d3ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6dbd7d57c7d3ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6DBD7D57C7D3CCD,
        GROUP_NAME,
        "count_rust_subscriptions_resourcegroups_f6dbd7d57c7d3ccd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6dbd7d57c7d3ccd)]
    fn reference_f6dbd7d57c7d3ccd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6dbd7d57c7d3ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0082582c18c3bf53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0082582C18C3BF53,
        GROUP_NAME,
        "count_rust_msbuild_coordinatortrace_pid_0082582c18c3bf53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0082582c18c3bf53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0082582c18c3bf53)]
    fn rust_0082582c18c3bf53(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0082582c18c3bf53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0082582c18c3bf53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0082582C18C3BF53,
        GROUP_NAME,
        "count_rust_msbuild_coordinatortrace_pid_0082582c18c3bf53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0082582c18c3bf53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0082582c18c3bf53)]
    fn reference_0082582c18c3bf53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0082582c18c3bf53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0379753e51aeda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0379753E51AEDA7D,
        GROUP_NAME,
        "count_rust_msbuild_commtrace_pid_d_0379753e51aeda7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0379753e51aeda7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0379753e51aeda7d)]
    fn rust_0379753e51aeda7d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0379753e51aeda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0379753e51aeda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0379753E51AEDA7D,
        GROUP_NAME,
        "count_rust_msbuild_commtrace_pid_d_0379753e51aeda7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0379753e51aeda7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0379753e51aeda7d)]
    fn reference_0379753e51aeda7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0379753e51aeda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35dc102720323536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35DC102720323536,
        GROUP_NAME,
        "count_rust_pattern_35dc102720323536"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35dc102720323536)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35dc102720323536)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35dc102720323536)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35dc102720323536)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35dc102720323536)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35dc102720323536)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35dc102720323536)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35dc102720323536)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35dc102720323536)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35dc102720323536)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35dc102720323536)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35dc102720323536)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35dc102720323536)]
    fn rust_35dc102720323536(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35dc102720323536"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35dc102720323536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35DC102720323536,
        GROUP_NAME,
        "count_rust_pattern_35dc102720323536"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35dc102720323536)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35dc102720323536)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35dc102720323536)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35dc102720323536)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35dc102720323536)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35dc102720323536)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35dc102720323536)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35dc102720323536)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35dc102720323536)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35dc102720323536)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35dc102720323536)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35dc102720323536)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35dc102720323536)]
    fn reference_35dc102720323536(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35dc102720323536"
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
                criterion::BenchmarkId::new(RUST_20D816C391C48613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20d816c391c48613(regime);
                    bencher.iter(|| rust_20d816c391c48613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20D816C391C48613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20d816c391c48613(regime);
                    bencher.iter(|| reference_20d816c391c48613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EF233A16D62ED69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ef233a16d62ed69(regime);
                    bencher.iter(|| rust_4ef233a16d62ed69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EF233A16D62ED69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ef233a16d62ed69(regime);
                    bencher.iter(|| reference_4ef233a16d62ed69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E429FFA4CA67667.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e429ffa4ca67667(regime);
                    bencher.iter(|| rust_5e429ffa4ca67667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E429FFA4CA67667.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e429ffa4ca67667(regime);
                    bencher.iter(|| reference_5e429ffa4ca67667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E70914451D4D8B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e70914451d4d8b7(regime);
                    bencher.iter(|| rust_6e70914451d4d8b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E70914451D4D8B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e70914451d4d8b7(regime);
                    bencher.iter(|| reference_6e70914451d4d8b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9338853EE3FB7EE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9338853ee3fb7ee1(regime);
                    bencher.iter(|| rust_9338853ee3fb7ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9338853EE3FB7EE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9338853ee3fb7ee1(regime);
                    bencher.iter(|| reference_9338853ee3fb7ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0A1E6643E6F07BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0a1e6643e6f07be(regime);
                    bencher.iter(|| rust_a0a1e6643e6f07be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0A1E6643E6F07BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0a1e6643e6f07be(regime);
                    bencher.iter(|| reference_a0a1e6643e6f07be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2DBC57D03343DEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2dbc57d03343deb(regime);
                    bencher.iter(|| rust_a2dbc57d03343deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2DBC57D03343DEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2dbc57d03343deb(regime);
                    bencher.iter(|| reference_a2dbc57d03343deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7F07AF4684A9F82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7f07af4684a9f82(regime);
                    bencher.iter(|| rust_b7f07af4684a9f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7F07AF4684A9F82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7f07af4684a9f82(regime);
                    bencher.iter(|| reference_b7f07af4684a9f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD8F184B6346780E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd8f184b6346780e(regime);
                    bencher.iter(|| rust_fd8f184b6346780e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD8F184B6346780E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd8f184b6346780e(regime);
                    bencher.iter(|| reference_fd8f184b6346780e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1ECCE5209617E27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1ecce5209617e27(regime);
                    bencher.iter(|| native_d1ecce5209617e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1ECCE5209617E27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1ecce5209617e27(regime);
                    bencher.iter(|| rust_d1ecce5209617e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1ECCE5209617E27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1ecce5209617e27(regime);
                    bencher.iter(|| reference_d1ecce5209617e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFCB88912922C70F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfcb88912922c70f(regime);
                    bencher.iter(|| native_dfcb88912922c70f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFCB88912922C70F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfcb88912922c70f(regime);
                    bencher.iter(|| rust_dfcb88912922c70f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFCB88912922C70F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfcb88912922c70f(regime);
                    bencher.iter(|| reference_dfcb88912922c70f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC9D444304BFEEE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec9d444304bfeee7(regime);
                    bencher.iter(|| native_ec9d444304bfeee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC9D444304BFEEE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9d444304bfeee7(regime);
                    bencher.iter(|| rust_ec9d444304bfeee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9D444304BFEEE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9d444304bfeee7(regime);
                    bencher.iter(|| reference_ec9d444304bfeee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17BBF2186C0B12AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17bbf2186c0b12ad(regime);
                    bencher.iter(|| native_17bbf2186c0b12ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17BBF2186C0B12AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17bbf2186c0b12ad(regime);
                    bencher.iter(|| rust_17bbf2186c0b12ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17BBF2186C0B12AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17bbf2186c0b12ad(regime);
                    bencher.iter(|| reference_17bbf2186c0b12ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_675E87109378C61D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_675e87109378c61d(regime);
                    bencher.iter(|| native_675e87109378c61d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_675E87109378C61D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_675e87109378c61d(regime);
                    bencher.iter(|| rust_675e87109378c61d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_675E87109378C61D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_675e87109378c61d(regime);
                    bencher.iter(|| reference_675e87109378c61d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84C9A0DF52235CF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84c9a0df52235cf1(regime);
                    bencher.iter(|| native_84c9a0df52235cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84C9A0DF52235CF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84c9a0df52235cf1(regime);
                    bencher.iter(|| rust_84c9a0df52235cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84C9A0DF52235CF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84c9a0df52235cf1(regime);
                    bencher.iter(|| reference_84c9a0df52235cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B7DE3FB6A2BEE59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b7de3fb6a2bee59(regime);
                    bencher.iter(|| native_8b7de3fb6a2bee59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B7DE3FB6A2BEE59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b7de3fb6a2bee59(regime);
                    bencher.iter(|| rust_8b7de3fb6a2bee59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B7DE3FB6A2BEE59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b7de3fb6a2bee59(regime);
                    bencher.iter(|| reference_8b7de3fb6a2bee59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96139F87795D8B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96139f87795d8b55(regime);
                    bencher.iter(|| native_96139f87795d8b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96139F87795D8B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96139f87795d8b55(regime);
                    bencher.iter(|| rust_96139f87795d8b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96139F87795D8B55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96139f87795d8b55(regime);
                    bencher.iter(|| reference_96139f87795d8b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F693127C1B1ABECD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f693127c1b1abecd(regime);
                    bencher.iter(|| native_f693127c1b1abecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F693127C1B1ABECD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f693127c1b1abecd(regime);
                    bencher.iter(|| rust_f693127c1b1abecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F693127C1B1ABECD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f693127c1b1abecd(regime);
                    bencher.iter(|| reference_f693127c1b1abecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C31A1AB1C103499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c31a1ab1c103499(regime);
                    bencher.iter(|| rust_1c31a1ab1c103499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C31A1AB1C103499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c31a1ab1c103499(regime);
                    bencher.iter(|| reference_1c31a1ab1c103499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C12A703B1AEA6B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c12a703b1aea6b1(regime);
                    bencher.iter(|| rust_3c12a703b1aea6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C12A703B1AEA6B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c12a703b1aea6b1(regime);
                    bencher.iter(|| reference_3c12a703b1aea6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9201E4444FD9960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9201e4444fd9960(regime);
                    bencher.iter(|| rust_d9201e4444fd9960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9201E4444FD9960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9201e4444fd9960(regime);
                    bencher.iter(|| reference_d9201e4444fd9960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0011D54AE2E5E0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0011d54ae2e5e0f(regime);
                    bencher.iter(|| rust_e0011d54ae2e5e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0011D54AE2E5E0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0011d54ae2e5e0f(regime);
                    bencher.iter(|| reference_e0011d54ae2e5e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_648DA1E59579CCD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_648da1e59579ccd9(regime);
                    bencher.iter(|| rust_648da1e59579ccd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_648DA1E59579CCD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_648da1e59579ccd9(regime);
                    bencher.iter(|| reference_648da1e59579ccd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E46934FCFC8EFCEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e46934fcfc8efcef(regime);
                    bencher.iter(|| native_e46934fcfc8efcef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E46934FCFC8EFCEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e46934fcfc8efcef(regime);
                    bencher.iter(|| rust_e46934fcfc8efcef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E46934FCFC8EFCEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e46934fcfc8efcef(regime);
                    bencher.iter(|| reference_e46934fcfc8efcef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21F3E53516FD1452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21f3e53516fd1452(regime);
                    bencher.iter(|| rust_21f3e53516fd1452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21F3E53516FD1452.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21f3e53516fd1452(regime);
                    bencher.iter(|| reference_21f3e53516fd1452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5239C00F74EC707C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5239c00f74ec707c(regime);
                    bencher.iter(|| rust_5239c00f74ec707c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5239C00F74EC707C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5239c00f74ec707c(regime);
                    bencher.iter(|| reference_5239c00f74ec707c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BB269DA73D83703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bb269da73d83703(regime);
                    bencher.iter(|| rust_0bb269da73d83703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BB269DA73D83703.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bb269da73d83703(regime);
                    bencher.iter(|| reference_0bb269da73d83703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A26EC588445F08F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a26ec588445f08f8(regime);
                    bencher.iter(|| rust_a26ec588445f08f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A26EC588445F08F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a26ec588445f08f8(regime);
                    bencher.iter(|| reference_a26ec588445f08f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6DBD7D57C7D3CCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6dbd7d57c7d3ccd(regime);
                    bencher.iter(|| rust_f6dbd7d57c7d3ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6DBD7D57C7D3CCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6dbd7d57c7d3ccd(regime);
                    bencher.iter(|| reference_f6dbd7d57c7d3ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0082582C18C3BF53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0082582c18c3bf53(regime);
                    bencher.iter(|| rust_0082582c18c3bf53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0082582C18C3BF53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0082582c18c3bf53(regime);
                    bencher.iter(|| reference_0082582c18c3bf53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0379753E51AEDA7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0379753e51aeda7d(regime);
                    bencher.iter(|| rust_0379753e51aeda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0379753E51AEDA7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0379753e51aeda7d(regime);
                    bencher.iter(|| reference_0379753e51aeda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35DC102720323536.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35dc102720323536(regime);
                    bencher.iter(|| rust_35dc102720323536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35DC102720323536.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35dc102720323536(regime);
                    bencher.iter(|| reference_35dc102720323536(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_20D816C391C48613 , REFERENCE_20D816C391C48613 , RUST_4EF233A16D62ED69 , REFERENCE_4EF233A16D62ED69 , RUST_5E429FFA4CA67667 , REFERENCE_5E429FFA4CA67667 , RUST_6E70914451D4D8B7 , REFERENCE_6E70914451D4D8B7 , RUST_9338853EE3FB7EE1 , REFERENCE_9338853EE3FB7EE1 , RUST_A0A1E6643E6F07BE , REFERENCE_A0A1E6643E6F07BE , RUST_A2DBC57D03343DEB , REFERENCE_A2DBC57D03343DEB , RUST_B7F07AF4684A9F82 , REFERENCE_B7F07AF4684A9F82 , RUST_FD8F184B6346780E , REFERENCE_FD8F184B6346780E , NATIVE_D1ECCE5209617E27 , RUST_D1ECCE5209617E27 , REFERENCE_D1ECCE5209617E27 , NATIVE_DFCB88912922C70F , RUST_DFCB88912922C70F , REFERENCE_DFCB88912922C70F , NATIVE_EC9D444304BFEEE7 , RUST_EC9D444304BFEEE7 , REFERENCE_EC9D444304BFEEE7 , NATIVE_17BBF2186C0B12AD , RUST_17BBF2186C0B12AD , REFERENCE_17BBF2186C0B12AD , NATIVE_675E87109378C61D , RUST_675E87109378C61D , REFERENCE_675E87109378C61D , NATIVE_84C9A0DF52235CF1 , RUST_84C9A0DF52235CF1 , REFERENCE_84C9A0DF52235CF1 , NATIVE_8B7DE3FB6A2BEE59 , RUST_8B7DE3FB6A2BEE59 , REFERENCE_8B7DE3FB6A2BEE59 , NATIVE_96139F87795D8B55 , RUST_96139F87795D8B55 , REFERENCE_96139F87795D8B55 , NATIVE_F693127C1B1ABECD , RUST_F693127C1B1ABECD , REFERENCE_F693127C1B1ABECD , RUST_1C31A1AB1C103499 , REFERENCE_1C31A1AB1C103499 , RUST_3C12A703B1AEA6B1 , REFERENCE_3C12A703B1AEA6B1 , RUST_D9201E4444FD9960 , REFERENCE_D9201E4444FD9960 , RUST_E0011D54AE2E5E0F , REFERENCE_E0011D54AE2E5E0F , RUST_648DA1E59579CCD9 , REFERENCE_648DA1E59579CCD9 , NATIVE_E46934FCFC8EFCEF , RUST_E46934FCFC8EFCEF , REFERENCE_E46934FCFC8EFCEF , RUST_21F3E53516FD1452 , REFERENCE_21F3E53516FD1452 , RUST_5239C00F74EC707C , REFERENCE_5239C00F74EC707C , RUST_0BB269DA73D83703 , REFERENCE_0BB269DA73D83703 , RUST_A26EC588445F08F8 , REFERENCE_A26EC588445F08F8 , RUST_F6DBD7D57C7D3CCD , REFERENCE_F6DBD7D57C7D3CCD , RUST_0082582C18C3BF53 , REFERENCE_0082582C18C3BF53 , RUST_0379753E51AEDA7D , REFERENCE_0379753E51AEDA7D , RUST_35DC102720323536 , REFERENCE_35DC102720323536] , } , } ,);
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
