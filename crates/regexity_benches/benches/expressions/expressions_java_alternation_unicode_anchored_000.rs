//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(^|[ .])(con|prn|aux|nul|com\\d|lpt\\d)($|[ .])",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(^|[ .])(con|prn|aux|nul|com\\d|lpt\\d)($|[ .])",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^|\\W)([a-z])", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^|\\W)([a-z])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(nn_top_user_op_counts_window_ms_\\d+)_op_.*?(total_count|count)$",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(nn_top_user_op_counts_window_ms_\\d+)_op_.*?(total_count|count)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^((\\\\.|[^\\\\.])+?)\\.", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^((\\\\.|[^\\\\.])+?)\\.", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(\\d+)(\\.(\\d+))($|[.-])?", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\d+)(\\.(\\d+))($|[.-])?", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(\\d+)(MiB/s|KiB/s|B/s)$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(\\d+)(MiB/s|KiB/s|B/s)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d+)(GiB|MiB|KiB|B)$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d+)(GiB|MiB|KiB|B)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\d+)(d|h|s|ms|us|µs|ns|m)$", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\d+)(d|h|s|ms|us|µs|ns|m)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(is|get)[A-Z].*", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(is|get)[A-Z].*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<fun>MIN|MAX)\\((?<val1>[0-9.]+[a-z]+)\\s*,\\s*(?<val2>[0-9.]+[a-z]+)\\)$",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?<fun>MIN|MAX)\\((?<val1>[0-9.]+[a-z]+)\\s*,\\s*(?<val2>[0-9.]+[a-z]+)\\)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(package|import) .*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(package|import) .*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(alpha|beta|rc)(\\d+)$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(alpha|beta|rc)(\\d+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)$",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)\\.(.+)$",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)\\.(.+)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(keys|entries|values|full)\\((.+)\\)$",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(keys|entries|values|full)\\((.+)\\)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(add|remove|commit|abort):\\[([^,]*),?([^,]*),?([^,]*)\\]\\[(\\d*)\\]$",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(add|remove|commit|abort):\\[([^,]*),?([^,]*),?([^,]*)\\]\\[(\\d*)\\]$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s+Returns (\\S+) (iff?\\s|when\\s|in case of|in the case of)",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\s+Returns (\\S+) (iff?\\s|when\\s|in case of|in the case of)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^\\s*(?<mode>strict|lax)\\s+(?<spec>.+)$",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^\\s*(?<mode>strict|lax)\\s+(?<spec>.+)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*\\**\\s*@(\\p{Alpha}+)(\\s|$)",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*\\**\\s*@(\\p{Alpha}+)(\\s|$)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^.*:(mockito-core|junit-jupiter-api):.*",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^.*:(mockito-core|junit-jupiter-api):.*",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^.*(?:connection.*(?:reset|closed|abort|broken)|broken.*pipe).*$",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^.*(?:connection.*(?:reset|closed|abort|broken)|broken.*pipe).*$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^op=(?<op>\\w+)(.user=(?<user>.*)|)\\.(TotalCount|count)$",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^op=(?<op>\\w+)(.user=(?<user>.*)|)\\.(TotalCount|count)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^@(param|property)\\s+\\[?([^\\s\\[\\]]+)]?",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^@(param|property)\\s+\\[?([^\\s\\[\\]]+)]?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^@(see|throws|exception) (.+)", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^@(see|throws|exception) (.+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^org\\.apache\\.maven:maven-(support|impl|di|core|cli|xml|jline|logging|executor|testing):.*",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^org\\.apache\\.maven:maven-(support|impl|di|core|cli|xml|jline|logging|executor|testing):.*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^org\\.apache\\.maven:maven-(artifact|builder-support|compat|embedder|model|model-builder|plugin-api|repository-metadata|resolver-provider|settings|settings-builder|toolchain-builder|toolchain-model):.*",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^org\\.apache\\.maven:maven-(artifact|builder-support|compat|embedder|model|model-builder|plugin-api|repository-metadata|resolver-provider|settings|settings-builder|toolchain-builder|toolchain-model):.*",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^</?(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|h2|h3|h4|h5|h6|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\\s|[/]?[>]|$)",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^</?(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|h2|h3|h4|h5|h6|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\\s|[/]?[>]|$)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^<(?:script|pre|style|textarea)(?:\\s|>|$)",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^<(?:script|pre|style|textarea)(?:\\s|>|$)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:java|javax\\.accessibility|javax\\.activation|javax\\.activity|javax\\.annotation|javax\\.batch\\.api|javax\\.batch\\.operations|javax\\.batch\\.runtime|javax\\.crypto|javax\\.decorator|javax\\.ejb|javax\\.el|javax\\.enterprise\\.concurrent|javax\\.enterprise\\.context|javax\\.enterprise\\.context\\.spi|javax\\.enterprise\\.deploy\\.model|javax\\.enterprise\\.deploy\\.shared|javax\\.enterprise\\.deploy\\.spi|javax\\.enterprise\\.event|javax\\.enterprise\\.inject|javax\\.enterprise\\.inject\\.spi|javax\\.enterprise\\.util|javax\\.faces|javax\\.imageio|javax\\.inject|javax\\.interceptor|javax\\.jms|javax\\.json|javax\\.jws|javax\\.lang\\.model|javax\\.mail|javax\\.management|javax\\.management\\.j2ee|javax\\.naming|javax\\.net|javax\\.persistence|javax\\.print|javax\\.resource|javax\\.rmi|javax\\.script|javax\\.security\\.auth|javax\\.security\\.auth\\.message|javax\\.security\\.cert|javax\\.security\\.jacc|javax\\.security\\.sasl|javax\\.servlet|javax\\.sound\\.midi|javax\\.sound\\.sampled|javax\\.sql|javax\\.swing|javax\\.tools|javax\\.transaction|javax\\.validation|javax\\.websocket|javax\\.ws\\.rs|javax\\.xml|javax\\.xml\\.bind|javax\\.xml\\.registry|javax\\.xml\\.rpc|javax\\.xml\\.soap|javax\\.xml\\.ws|org\\.ietf\\.jgss|org\\.omg\\.CORBA|org\\.omg\\.CosNaming|org\\.omg\\.Dynamic|org\\.omg\\.DynamicAny|org\\.omg\\.IOP|org\\.omg\\.Messaging|org\\.omg\\.PortableInterceptor|org\\.omg\\.PortableServer|org\\.omg\\.SendingContext|org\\.omg\\.stub\\.java\\.rmi|org\\.w3c\\.dom|org\\.xml\\.sax|org\\.apache\\.kafka|org\\.slf4j)\\..*$",
    dialect = Java
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?:java|javax\\.accessibility|javax\\.activation|javax\\.activity|javax\\.annotation|javax\\.batch\\.api|javax\\.batch\\.operations|javax\\.batch\\.runtime|javax\\.crypto|javax\\.decorator|javax\\.ejb|javax\\.el|javax\\.enterprise\\.concurrent|javax\\.enterprise\\.context|javax\\.enterprise\\.context\\.spi|javax\\.enterprise\\.deploy\\.model|javax\\.enterprise\\.deploy\\.shared|javax\\.enterprise\\.deploy\\.spi|javax\\.enterprise\\.event|javax\\.enterprise\\.inject|javax\\.enterprise\\.inject\\.spi|javax\\.enterprise\\.util|javax\\.faces|javax\\.imageio|javax\\.inject|javax\\.interceptor|javax\\.jms|javax\\.json|javax\\.jws|javax\\.lang\\.model|javax\\.mail|javax\\.management|javax\\.management\\.j2ee|javax\\.naming|javax\\.net|javax\\.persistence|javax\\.print|javax\\.resource|javax\\.rmi|javax\\.script|javax\\.security\\.auth|javax\\.security\\.auth\\.message|javax\\.security\\.cert|javax\\.security\\.jacc|javax\\.security\\.sasl|javax\\.servlet|javax\\.sound\\.midi|javax\\.sound\\.sampled|javax\\.sql|javax\\.swing|javax\\.tools|javax\\.transaction|javax\\.validation|javax\\.websocket|javax\\.ws\\.rs|javax\\.xml|javax\\.xml\\.bind|javax\\.xml\\.registry|javax\\.xml\\.rpc|javax\\.xml\\.soap|javax\\.xml\\.ws|org\\.ietf\\.jgss|org\\.omg\\.CORBA|org\\.omg\\.CosNaming|org\\.omg\\.Dynamic|org\\.omg\\.DynamicAny|org\\.omg\\.IOP|org\\.omg\\.Messaging|org\\.omg\\.PortableInterceptor|org\\.omg\\.PortableServer|org\\.omg\\.SendingContext|org\\.omg\\.stub\\.java\\.rmi|org\\.w3c\\.dom|org\\.xml\\.sax|org\\.apache\\.kafka|org\\.slf4j)\\..*$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\b(http|https|file|ftp)://[^\\s<>]+[^\\s<>,\\.:\"'()\\[\\]=]",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\b(http|https|file|ftp)://[^\\s<>]+[^\\s<>,\\.:\"'()\\[\\]=]",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\bfile:(?:/|[A-Za-z]:)[^\\s()\\[\\]]*[^\\s()\\[\\]:;?!,.]",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\bfile:(?:/|[A-Za-z]:)[^\\s()\\[\\]]*[^\\s()\\[\\]:;?!,.]",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    ".*(?:^|\\s)-Xmx(\\d+)([gGmMkK]?)(?:$|\\s).*",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    ".*(?:^|\\s)-Xmx(\\d+)([gGmMkK]?)(?:$|\\s).*",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2942usize,
        id: "892d704f465dca18",
        pattern: "(^|[ .])(con|prn|aux|nul|com\\d|lpt\\d)($|[ .])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
        dialect: "java",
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
        index: 2963usize,
        id: "68a4cd8a5544aa6c",
        pattern: "(^|\\W)([a-z])",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/demo/share/jfc/Font2DTest/RangeMenu.java",
        dialect: "java",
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
        index: 10231usize,
        id: "4de2c8f799902121",
        pattern: "^(nn_top_user_op_counts_window_ms_\\d+)_op_.*?(total_count|count)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/sink/PrometheusMetricsSink.java",
        dialect: "java",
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
        index: 8812usize,
        id: "d56ba69b18f87921",
        pattern: "^((\\\\.|[^\\\\.])+?)\\.",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi-private/src/main/java/org/keycloak/utils/JsonUtils.java",
        dialect: "java",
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
        index: 9958usize,
        id: "cc8de5f781153313",
        pattern: "^(\\d+)(\\.(\\d+))($|[.-])?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-sql-jdbc-driver/src/main/java/org/apache/flink/table/jdbc/DriverInfo.java",
        dialect: "java",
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
        index: 9957usize,
        id: "96b4980db12fb1dc",
        pattern: "^(\\d+)(MiB/s|KiB/s|B/s)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/config/DataRateSpec.java",
        dialect: "java",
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
        index: 9956usize,
        id: "489df04a65600d78",
        pattern: "^(\\d+)(GiB|MiB|KiB|B)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/config/DataStorageSpec.java",
        dialect: "java",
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
        index: 9961usize,
        id: "5a03775b1f9b91f5",
        pattern: "^(\\d+)(d|h|s|ms|us|µs|ns|m)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/config/DurationSpec.java",
        dialect: "java",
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
        index: 10210usize,
        id: "4fc53b359cb0e358",
        pattern: "^(is|get)[A-Z].*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/MissingJavadocMethodCheck.java",
        dialect: "java",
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
        index: 9343usize,
        id: "8996d6adf7990408",
        pattern: "^(?<fun>MIN|MAX)\\((?<val1>[0-9.]+[a-z]+)\\s*,\\s*(?<val2>[0-9.]+[a-z]+)\\)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/reads/HybridSpeculativeRetryPolicy.java",
        dialect: "java",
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
        index: 10242usize,
        id: "e78f265cb595a71b",
        pattern: "^(package|import) .*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/sizes/LineLengthCheck.java",
        dialect: "java",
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
        index: 10098usize,
        id: "a9242314046702cf",
        pattern: "^(alpha|beta|rc)(\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/release/QualifiedVersion.java",
        dialect: "java",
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
        index: 10260usize,
        id: "6c38e566af59eaea",
        pattern: "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/ThemeResourcesParser.java",
        dialect: "java",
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
        index: 10261usize,
        id: "9fb71d8f80e34b62",
        pattern: "^(styles|stylesCommon|scripts|favicons)\\.([^.]+)\\.(.+)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/ThemeResourcesParser.java",
        dialect: "java",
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
        index: 10216usize,
        id: "7b789f6b97377f1a",
        pattern: "^(keys|entries|values|full)\\((.+)\\)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/index/TargetParser.java",
        dialect: "java",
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
        index: 10096usize,
        id: "83e621fb62886df6",
        pattern: "^(add|remove|commit|abort):\\[([^,]*),?([^,]*),?([^,]*)\\]\\[(\\d*)\\]$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/lifecycle/LogRecord.java",
        dialect: "java",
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
        index: 12270usize,
        id: "54ec07315ad54acd",
        pattern: "^\\s+Returns (\\S+) (iff?\\s|when\\s|in case of|in the case of)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/MismatchedJavadocCodeInspection.java",
        dialect: "java",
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
        index: 12072usize,
        id: "31785ecbf98650ef",
        pattern: "^\\s*(?<mode>strict|lax)\\s+(?<spec>.+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-runtime/src/main/java/org/apache/flink/table/runtime/functions/SqlJsonUtils.java",
        dialect: "java",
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
        index: 12188usize,
        id: "29dcad34ea333137",
        pattern: "^\\s*\\**\\s*@(\\p{Alpha}+)(\\s|$)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/utils/BlockTagUtil.java",
        dialect: "java",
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
        index: 10382usize,
        id: "3fcf1b2ca9390f51",
        pattern: "^.*:(mockito-core|junit-jupiter-api):.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
        dialect: "java",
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
        index: 10377usize,
        id: "4e713036e374aecc",
        pattern: "^.*(?:connection.*(?:reset|closed|abort|broken)|broken.*pipe).*$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/SslHandler.java",
        dialect: "java",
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
        index: 12756usize,
        id: "b6a8b30584bb97a1",
        pattern: "^op=(?<op>\\w+)(.user=(?<user>.*)|)\\.(TotalCount|count)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/sink/PrometheusMetricsSink.java",
        dialect: "java",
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
        index: 10637usize,
        id: "b2456d8903b9ea83",
        pattern: "^@(param|property)\\s+\\[?([^\\s\\[\\]]+)]?",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/OutdatedDocumentation.kt",
        dialect: "java",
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
        index: 10638usize,
        id: "9bf8c6e6ce6d8b57",
        pattern: "^@(see|throws|exception) (.+)",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedImport.kt",
        dialect: "java",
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
        index: 12763usize,
        id: "3ff33f8b11a16849",
        pattern: "^org\\.apache\\.maven:maven-(support|impl|di|core|cli|xml|jline|logging|executor|testing):.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
        dialect: "java",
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
        index: 12762usize,
        id: "d30a479b2af7698a",
        pattern: "^org\\.apache\\.maven:maven-(artifact|builder-support|compat|embedder|model|model-builder|plugin-api|repository-metadata|resolver-provider|settings|settings-builder|toolchain-builder|toolchain-model):.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
        dialect: "java",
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
        index: 10577usize,
        id: "535baa1dd9e552f0",
        pattern: "^</?(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|h2|h3|h4|h5|h6|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\\s|[/]?[>]|$)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
        dialect: "java",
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
        index: 10568usize,
        id: "ed58b139be2a7197",
        pattern: "^<(?:script|pre|style|textarea)(?:\\s|>|$)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
        dialect: "java",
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
        index: 9293usize,
        id: "a2aa14e335fe9e58",
        pattern: "^(?:java|javax\\.accessibility|javax\\.activation|javax\\.activity|javax\\.annotation|javax\\.batch\\.api|javax\\.batch\\.operations|javax\\.batch\\.runtime|javax\\.crypto|javax\\.decorator|javax\\.ejb|javax\\.el|javax\\.enterprise\\.concurrent|javax\\.enterprise\\.context|javax\\.enterprise\\.context\\.spi|javax\\.enterprise\\.deploy\\.model|javax\\.enterprise\\.deploy\\.shared|javax\\.enterprise\\.deploy\\.spi|javax\\.enterprise\\.event|javax\\.enterprise\\.inject|javax\\.enterprise\\.inject\\.spi|javax\\.enterprise\\.util|javax\\.faces|javax\\.imageio|javax\\.inject|javax\\.interceptor|javax\\.jms|javax\\.json|javax\\.jws|javax\\.lang\\.model|javax\\.mail|javax\\.management|javax\\.management\\.j2ee|javax\\.naming|javax\\.net|javax\\.persistence|javax\\.print|javax\\.resource|javax\\.rmi|javax\\.script|javax\\.security\\.auth|javax\\.security\\.auth\\.message|javax\\.security\\.cert|javax\\.security\\.jacc|javax\\.security\\.sasl|javax\\.servlet|javax\\.sound\\.midi|javax\\.sound\\.sampled|javax\\.sql|javax\\.swing|javax\\.tools|javax\\.transaction|javax\\.validation|javax\\.websocket|javax\\.ws\\.rs|javax\\.xml|javax\\.xml\\.bind|javax\\.xml\\.registry|javax\\.xml\\.rpc|javax\\.xml\\.soap|javax\\.xml\\.ws|org\\.ietf\\.jgss|org\\.omg\\.CORBA|org\\.omg\\.CosNaming|org\\.omg\\.Dynamic|org\\.omg\\.DynamicAny|org\\.omg\\.IOP|org\\.omg\\.Messaging|org\\.omg\\.PortableInterceptor|org\\.omg\\.PortableServer|org\\.omg\\.SendingContext|org\\.omg\\.stub\\.java\\.rmi|org\\.w3c\\.dom|org\\.xml\\.sax|org\\.apache\\.kafka|org\\.slf4j)\\..*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/connect/runtime/src/main/java/org/apache/kafka/connect/runtime/isolation/PluginUtils.java",
        dialect: "java",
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
        index: 7703usize,
        id: "cf6c5ede78661fc9",
        pattern: "\\b(http|https|file|ftp)://[^\\s<>]+[^\\s<>,\\.:\"'()\\[\\]=]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/console/UrlAnnotator.java",
        dialect: "java",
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
        index: 7910usize,
        id: "bf9d7da499feaeb9",
        pattern: "\\bfile:(?:/|[A-Za-z]:)[^\\s()\\[\\]]*[^\\s()\\[\\]:;?!,.]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
        dialect: "java",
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
        index: 3427usize,
        id: "10af2b6ef14efc7d",
        pattern: ".*(?:^|\\s)-Xmx(\\d+)([gGmMkK]?)(?:$|\\s).*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-mapreduce-project/hadoop-mapreduce-client/hadoop-mapreduce-client-core/src/main/java/org/apache/hadoop/mapred/JobConf.java",
        dialect: "java",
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
    fn setup_native_892d704f465dca18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_892D704F465DCA18,
        GROUP_NAME,
        "count_java_con_prn_aux_nul_892d704f465dca18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_892d704f465dca18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_892d704f465dca18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_892d704f465dca18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_892d704f465dca18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_892d704f465dca18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_892d704f465dca18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_892d704f465dca18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_892d704f465dca18)]
    #[bench::space_run(args = (8usize), setup = setup_native_892d704f465dca18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_892d704f465dca18)]
    #[bench::alternating(args = (10usize), setup = setup_native_892d704f465dca18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_892d704f465dca18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_892d704f465dca18)]
    fn native_892d704f465dca18(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_892d704f465dca18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_892d704f465dca18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_892D704F465DCA18,
        GROUP_NAME,
        "count_rust_con_prn_aux_nul_892d704f465dca18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_892d704f465dca18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_892d704f465dca18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_892d704f465dca18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_892d704f465dca18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_892d704f465dca18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_892d704f465dca18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_892d704f465dca18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_892d704f465dca18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_892d704f465dca18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_892d704f465dca18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_892d704f465dca18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_892d704f465dca18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_892d704f465dca18)]
    fn rust_892d704f465dca18(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_892d704f465dca18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_892d704f465dca18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_892D704F465DCA18,
        GROUP_NAME,
        "count_rust_con_prn_aux_nul_892d704f465dca18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_892d704f465dca18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_892d704f465dca18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_892d704f465dca18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_892d704f465dca18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_892d704f465dca18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_892d704f465dca18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_892d704f465dca18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_892d704f465dca18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_892d704f465dca18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_892d704f465dca18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_892d704f465dca18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_892d704f465dca18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_892d704f465dca18)]
    fn reference_892d704f465dca18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_892d704f465dca18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68a4cd8a5544aa6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68A4CD8A5544AA6C,
        GROUP_NAME,
        "count_java_w_a_z_68a4cd8a5544aa6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68a4cd8a5544aa6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68a4cd8a5544aa6c)]
    fn native_68a4cd8a5544aa6c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68a4cd8a5544aa6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a4cd8a5544aa6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68A4CD8A5544AA6C, GROUP_NAME, "count_rust_w_a_z_68a4cd8a5544aa6c")]
    #[bench::empty(args = (0usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a4cd8a5544aa6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a4cd8a5544aa6c)]
    fn rust_68a4cd8a5544aa6c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a4cd8a5544aa6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a4cd8a5544aa6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A4CD8A5544AA6C,
        GROUP_NAME,
        "count_rust_w_a_z_68a4cd8a5544aa6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a4cd8a5544aa6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a4cd8a5544aa6c)]
    fn reference_68a4cd8a5544aa6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a4cd8a5544aa6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4de2c8f799902121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DE2C8F799902121,
        GROUP_NAME,
        "count_java_nn_top_user_op_4de2c8f799902121"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4de2c8f799902121)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4de2c8f799902121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4de2c8f799902121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4de2c8f799902121)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4de2c8f799902121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4de2c8f799902121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4de2c8f799902121)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4de2c8f799902121)]
    #[bench::space_run(args = (8usize), setup = setup_native_4de2c8f799902121)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4de2c8f799902121)]
    #[bench::alternating(args = (10usize), setup = setup_native_4de2c8f799902121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4de2c8f799902121)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4de2c8f799902121)]
    fn native_4de2c8f799902121(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4de2c8f799902121"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4de2c8f799902121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DE2C8F799902121,
        GROUP_NAME,
        "count_rust_nn_top_user_op_4de2c8f799902121"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4de2c8f799902121)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4de2c8f799902121)]
    fn rust_4de2c8f799902121(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4de2c8f799902121"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4de2c8f799902121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DE2C8F799902121,
        GROUP_NAME,
        "count_rust_nn_top_user_op_4de2c8f799902121"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4de2c8f799902121)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4de2c8f799902121)]
    fn reference_4de2c8f799902121(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4de2c8f799902121"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d56ba69b18f87921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D56BA69B18F87921,
        GROUP_NAME,
        "count_java_pattern_d56ba69b18f87921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::space_run(args = (8usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::alternating(args = (10usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d56ba69b18f87921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d56ba69b18f87921)]
    fn native_d56ba69b18f87921(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d56ba69b18f87921"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d56ba69b18f87921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D56BA69B18F87921,
        GROUP_NAME,
        "count_rust_pattern_d56ba69b18f87921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d56ba69b18f87921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d56ba69b18f87921)]
    fn rust_d56ba69b18f87921(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d56ba69b18f87921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d56ba69b18f87921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D56BA69B18F87921,
        GROUP_NAME,
        "count_rust_pattern_d56ba69b18f87921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d56ba69b18f87921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d56ba69b18f87921)]
    fn reference_d56ba69b18f87921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d56ba69b18f87921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc8de5f781153313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CC8DE5F781153313, GROUP_NAME, "count_java_d_d_cc8de5f781153313")]
    #[bench::empty(args = (0usize), setup = setup_native_cc8de5f781153313)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc8de5f781153313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc8de5f781153313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc8de5f781153313)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc8de5f781153313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc8de5f781153313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc8de5f781153313)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc8de5f781153313)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc8de5f781153313)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc8de5f781153313)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc8de5f781153313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc8de5f781153313)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc8de5f781153313)]
    fn native_cc8de5f781153313(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc8de5f781153313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc8de5f781153313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CC8DE5F781153313, GROUP_NAME, "count_rust_d_d_cc8de5f781153313")]
    #[bench::empty(args = (0usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc8de5f781153313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc8de5f781153313)]
    fn rust_cc8de5f781153313(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc8de5f781153313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc8de5f781153313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC8DE5F781153313,
        GROUP_NAME,
        "count_rust_d_d_cc8de5f781153313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc8de5f781153313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc8de5f781153313)]
    fn reference_cc8de5f781153313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc8de5f781153313"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96b4980db12fb1dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96B4980DB12FB1DC,
        GROUP_NAME,
        "count_java_d_mib_s_kib_96b4980db12fb1dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96b4980db12fb1dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96b4980db12fb1dc)]
    fn native_96b4980db12fb1dc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96b4980db12fb1dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96b4980db12fb1dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96B4980DB12FB1DC,
        GROUP_NAME,
        "count_rust_d_mib_s_kib_96b4980db12fb1dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96b4980db12fb1dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96b4980db12fb1dc)]
    fn rust_96b4980db12fb1dc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96b4980db12fb1dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96b4980db12fb1dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96B4980DB12FB1DC,
        GROUP_NAME,
        "count_rust_d_mib_s_kib_96b4980db12fb1dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96b4980db12fb1dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96b4980db12fb1dc)]
    fn reference_96b4980db12fb1dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96b4980db12fb1dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_489df04a65600d78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_489DF04A65600D78,
        GROUP_NAME,
        "count_java_d_gib_mib_kib_489df04a65600d78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_489df04a65600d78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_489df04a65600d78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_489df04a65600d78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_489df04a65600d78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_489df04a65600d78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_489df04a65600d78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_489df04a65600d78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_489df04a65600d78)]
    #[bench::space_run(args = (8usize), setup = setup_native_489df04a65600d78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_489df04a65600d78)]
    #[bench::alternating(args = (10usize), setup = setup_native_489df04a65600d78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_489df04a65600d78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_489df04a65600d78)]
    fn native_489df04a65600d78(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_489df04a65600d78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_489df04a65600d78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_489DF04A65600D78,
        GROUP_NAME,
        "count_rust_d_gib_mib_kib_489df04a65600d78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_489df04a65600d78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_489df04a65600d78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_489df04a65600d78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_489df04a65600d78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_489df04a65600d78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_489df04a65600d78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_489df04a65600d78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_489df04a65600d78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_489df04a65600d78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_489df04a65600d78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_489df04a65600d78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_489df04a65600d78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_489df04a65600d78)]
    fn rust_489df04a65600d78(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_489df04a65600d78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_489df04a65600d78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_489DF04A65600D78,
        GROUP_NAME,
        "count_rust_d_gib_mib_kib_489df04a65600d78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_489df04a65600d78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_489df04a65600d78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_489df04a65600d78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_489df04a65600d78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_489df04a65600d78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_489df04a65600d78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_489df04a65600d78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_489df04a65600d78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_489df04a65600d78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_489df04a65600d78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_489df04a65600d78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_489df04a65600d78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_489df04a65600d78)]
    fn reference_489df04a65600d78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_489df04a65600d78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a03775b1f9b91f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A03775B1F9B91F5,
        GROUP_NAME,
        "count_java_d_d_h_s_5a03775b1f9b91f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a03775b1f9b91f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a03775b1f9b91f5)]
    fn native_5a03775b1f9b91f5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a03775b1f9b91f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a03775b1f9b91f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A03775B1F9B91F5,
        GROUP_NAME,
        "count_rust_d_d_h_s_5a03775b1f9b91f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a03775b1f9b91f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a03775b1f9b91f5)]
    fn rust_5a03775b1f9b91f5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a03775b1f9b91f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a03775b1f9b91f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A03775B1F9B91F5,
        GROUP_NAME,
        "count_rust_d_d_h_s_5a03775b1f9b91f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a03775b1f9b91f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a03775b1f9b91f5)]
    fn reference_5a03775b1f9b91f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a03775b1f9b91f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fc53b359cb0e358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FC53B359CB0E358,
        GROUP_NAME,
        "count_java_is_get_a_z_4fc53b359cb0e358"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fc53b359cb0e358)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fc53b359cb0e358)]
    fn native_4fc53b359cb0e358(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fc53b359cb0e358"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fc53b359cb0e358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FC53B359CB0E358,
        GROUP_NAME,
        "count_rust_is_get_a_z_4fc53b359cb0e358"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fc53b359cb0e358)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fc53b359cb0e358)]
    fn rust_4fc53b359cb0e358(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fc53b359cb0e358"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fc53b359cb0e358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FC53B359CB0E358,
        GROUP_NAME,
        "count_rust_is_get_a_z_4fc53b359cb0e358"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fc53b359cb0e358)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fc53b359cb0e358)]
    fn reference_4fc53b359cb0e358(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fc53b359cb0e358"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8996d6adf7990408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8996D6ADF7990408,
        GROUP_NAME,
        "count_java_fun_min_max_val1_8996d6adf7990408"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8996d6adf7990408)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8996d6adf7990408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8996d6adf7990408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8996d6adf7990408)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8996d6adf7990408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8996d6adf7990408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8996d6adf7990408)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8996d6adf7990408)]
    #[bench::space_run(args = (8usize), setup = setup_native_8996d6adf7990408)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8996d6adf7990408)]
    #[bench::alternating(args = (10usize), setup = setup_native_8996d6adf7990408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8996d6adf7990408)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8996d6adf7990408)]
    fn native_8996d6adf7990408(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8996d6adf7990408"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8996d6adf7990408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8996D6ADF7990408,
        GROUP_NAME,
        "count_rust_fun_min_max_val1_8996d6adf7990408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8996d6adf7990408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8996d6adf7990408)]
    fn rust_8996d6adf7990408(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8996d6adf7990408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8996d6adf7990408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8996D6ADF7990408,
        GROUP_NAME,
        "count_rust_fun_min_max_val1_8996d6adf7990408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8996d6adf7990408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8996d6adf7990408)]
    fn reference_8996d6adf7990408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8996d6adf7990408"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e78f265cb595a71b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E78F265CB595A71B,
        GROUP_NAME,
        "count_java_package_import_e78f265cb595a71b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e78f265cb595a71b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e78f265cb595a71b)]
    fn native_e78f265cb595a71b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e78f265cb595a71b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e78f265cb595a71b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E78F265CB595A71B,
        GROUP_NAME,
        "count_rust_package_import_e78f265cb595a71b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e78f265cb595a71b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e78f265cb595a71b)]
    fn rust_e78f265cb595a71b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e78f265cb595a71b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e78f265cb595a71b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E78F265CB595A71B,
        GROUP_NAME,
        "count_rust_package_import_e78f265cb595a71b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e78f265cb595a71b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e78f265cb595a71b)]
    fn reference_e78f265cb595a71b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e78f265cb595a71b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9242314046702cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9242314046702CF,
        GROUP_NAME,
        "count_java_alpha_beta_rc_d_a9242314046702cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9242314046702cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9242314046702cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9242314046702cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9242314046702cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9242314046702cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9242314046702cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9242314046702cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9242314046702cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9242314046702cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9242314046702cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9242314046702cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9242314046702cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9242314046702cf)]
    fn native_a9242314046702cf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9242314046702cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9242314046702cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9242314046702CF,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_d_a9242314046702cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9242314046702cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9242314046702cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9242314046702cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9242314046702cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9242314046702cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9242314046702cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9242314046702cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9242314046702cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9242314046702cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9242314046702cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9242314046702cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9242314046702cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9242314046702cf)]
    fn rust_a9242314046702cf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9242314046702cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9242314046702cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9242314046702CF,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_d_a9242314046702cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9242314046702cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9242314046702cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9242314046702cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9242314046702cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9242314046702cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9242314046702cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9242314046702cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9242314046702cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9242314046702cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9242314046702cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9242314046702cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9242314046702cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9242314046702cf)]
    fn reference_a9242314046702cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9242314046702cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c38e566af59eaea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C38E566AF59EAEA,
        GROUP_NAME,
        "count_java_styles_stylescommon_scripts_6c38e566af59eaea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c38e566af59eaea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c38e566af59eaea)]
    fn native_6c38e566af59eaea(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c38e566af59eaea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c38e566af59eaea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C38E566AF59EAEA,
        GROUP_NAME,
        "count_rust_styles_stylescommon_scripts_6c38e566af59eaea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c38e566af59eaea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c38e566af59eaea)]
    fn rust_6c38e566af59eaea(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c38e566af59eaea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c38e566af59eaea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C38E566AF59EAEA,
        GROUP_NAME,
        "count_rust_styles_stylescommon_scripts_6c38e566af59eaea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c38e566af59eaea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c38e566af59eaea)]
    fn reference_6c38e566af59eaea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c38e566af59eaea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fb71d8f80e34b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FB71D8F80E34B62,
        GROUP_NAME,
        "count_java_styles_stylescommon_scripts_9fb71d8f80e34b62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fb71d8f80e34b62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fb71d8f80e34b62)]
    fn native_9fb71d8f80e34b62(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fb71d8f80e34b62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fb71d8f80e34b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FB71D8F80E34B62,
        GROUP_NAME,
        "count_rust_styles_stylescommon_scripts_9fb71d8f80e34b62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fb71d8f80e34b62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fb71d8f80e34b62)]
    fn rust_9fb71d8f80e34b62(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fb71d8f80e34b62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb71d8f80e34b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB71D8F80E34B62,
        GROUP_NAME,
        "count_rust_styles_stylescommon_scripts_9fb71d8f80e34b62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb71d8f80e34b62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb71d8f80e34b62)]
    fn reference_9fb71d8f80e34b62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb71d8f80e34b62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b789f6b97377f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B789F6B97377F1A,
        GROUP_NAME,
        "count_java_keys_entries_values_full_7b789f6b97377f1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b789f6b97377f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b789f6b97377f1a)]
    fn native_7b789f6b97377f1a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b789f6b97377f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b789f6b97377f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B789F6B97377F1A,
        GROUP_NAME,
        "count_rust_keys_entries_values_full_7b789f6b97377f1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b789f6b97377f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b789f6b97377f1a)]
    fn rust_7b789f6b97377f1a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b789f6b97377f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b789f6b97377f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B789F6B97377F1A,
        GROUP_NAME,
        "count_rust_keys_entries_values_full_7b789f6b97377f1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b789f6b97377f1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b789f6b97377f1a)]
    fn reference_7b789f6b97377f1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b789f6b97377f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83e621fb62886df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83E621FB62886DF6,
        GROUP_NAME,
        "count_java_add_remove_commit_abort_83e621fb62886df6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83e621fb62886df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83e621fb62886df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83e621fb62886df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83e621fb62886df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83e621fb62886df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83e621fb62886df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83e621fb62886df6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83e621fb62886df6)]
    #[bench::space_run(args = (8usize), setup = setup_native_83e621fb62886df6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83e621fb62886df6)]
    #[bench::alternating(args = (10usize), setup = setup_native_83e621fb62886df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83e621fb62886df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83e621fb62886df6)]
    fn native_83e621fb62886df6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83e621fb62886df6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83e621fb62886df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83E621FB62886DF6,
        GROUP_NAME,
        "count_rust_add_remove_commit_abort_83e621fb62886df6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83e621fb62886df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83e621fb62886df6)]
    fn rust_83e621fb62886df6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83e621fb62886df6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83e621fb62886df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83E621FB62886DF6,
        GROUP_NAME,
        "count_rust_add_remove_commit_abort_83e621fb62886df6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83e621fb62886df6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83e621fb62886df6)]
    fn reference_83e621fb62886df6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83e621fb62886df6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54ec07315ad54acd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54EC07315AD54ACD,
        GROUP_NAME,
        "count_java_s_returns_s_iff_54ec07315ad54acd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::space_run(args = (8usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::alternating(args = (10usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54ec07315ad54acd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54ec07315ad54acd)]
    fn native_54ec07315ad54acd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54ec07315ad54acd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54ec07315ad54acd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54EC07315AD54ACD,
        GROUP_NAME,
        "count_rust_s_returns_s_iff_54ec07315ad54acd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54ec07315ad54acd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54ec07315ad54acd)]
    fn rust_54ec07315ad54acd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54ec07315ad54acd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54ec07315ad54acd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54EC07315AD54ACD,
        GROUP_NAME,
        "count_rust_s_returns_s_iff_54ec07315ad54acd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54ec07315ad54acd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54ec07315ad54acd)]
    fn reference_54ec07315ad54acd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54ec07315ad54acd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31785ecbf98650ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31785ECBF98650EF,
        GROUP_NAME,
        "count_java_s_mode_strict_lax_31785ecbf98650ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31785ecbf98650ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31785ecbf98650ef)]
    fn native_31785ecbf98650ef(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31785ecbf98650ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31785ecbf98650ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31785ECBF98650EF,
        GROUP_NAME,
        "count_rust_s_mode_strict_lax_31785ecbf98650ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31785ecbf98650ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31785ecbf98650ef)]
    fn rust_31785ecbf98650ef(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31785ecbf98650ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31785ecbf98650ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31785ECBF98650EF,
        GROUP_NAME,
        "count_rust_s_mode_strict_lax_31785ecbf98650ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31785ecbf98650ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31785ecbf98650ef)]
    fn reference_31785ecbf98650ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31785ecbf98650ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29dcad34ea333137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29DCAD34EA333137,
        GROUP_NAME,
        "count_java_s_s_p_alpha_29dcad34ea333137"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29dcad34ea333137)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29dcad34ea333137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29dcad34ea333137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29dcad34ea333137)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29dcad34ea333137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29dcad34ea333137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29dcad34ea333137)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29dcad34ea333137)]
    #[bench::space_run(args = (8usize), setup = setup_native_29dcad34ea333137)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29dcad34ea333137)]
    #[bench::alternating(args = (10usize), setup = setup_native_29dcad34ea333137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29dcad34ea333137)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29dcad34ea333137)]
    fn native_29dcad34ea333137(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29dcad34ea333137"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29dcad34ea333137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29DCAD34EA333137,
        GROUP_NAME,
        "count_rust_s_s_p_alpha_29dcad34ea333137"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29dcad34ea333137)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29dcad34ea333137)]
    fn rust_29dcad34ea333137(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29dcad34ea333137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29dcad34ea333137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29DCAD34EA333137,
        GROUP_NAME,
        "count_rust_s_s_p_alpha_29dcad34ea333137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29dcad34ea333137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29dcad34ea333137)]
    fn reference_29dcad34ea333137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29dcad34ea333137"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fcf1b2ca9390f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FCF1B2CA9390F51,
        GROUP_NAME,
        "count_java_mockito_core_junit_jupiter_3fcf1b2ca9390f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fcf1b2ca9390f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fcf1b2ca9390f51)]
    fn native_3fcf1b2ca9390f51(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fcf1b2ca9390f51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fcf1b2ca9390f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FCF1B2CA9390F51,
        GROUP_NAME,
        "count_rust_mockito_core_junit_jupiter_3fcf1b2ca9390f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fcf1b2ca9390f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fcf1b2ca9390f51)]
    fn rust_3fcf1b2ca9390f51(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fcf1b2ca9390f51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fcf1b2ca9390f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FCF1B2CA9390F51,
        GROUP_NAME,
        "count_rust_mockito_core_junit_jupiter_3fcf1b2ca9390f51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fcf1b2ca9390f51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fcf1b2ca9390f51)]
    fn reference_3fcf1b2ca9390f51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fcf1b2ca9390f51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e713036e374aecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E713036E374AECC,
        GROUP_NAME,
        "count_java_connection_reset_closed_abor_4e713036e374aecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e713036e374aecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e713036e374aecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e713036e374aecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e713036e374aecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e713036e374aecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e713036e374aecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e713036e374aecc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e713036e374aecc)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e713036e374aecc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e713036e374aecc)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e713036e374aecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e713036e374aecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e713036e374aecc)]
    fn native_4e713036e374aecc(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e713036e374aecc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e713036e374aecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E713036E374AECC,
        GROUP_NAME,
        "count_rust_connection_reset_closed_abor_4e713036e374aecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e713036e374aecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e713036e374aecc)]
    fn rust_4e713036e374aecc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e713036e374aecc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e713036e374aecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E713036E374AECC,
        GROUP_NAME,
        "count_rust_connection_reset_closed_abor_4e713036e374aecc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e713036e374aecc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e713036e374aecc)]
    fn reference_4e713036e374aecc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e713036e374aecc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6a8b30584bb97a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6A8B30584BB97A1,
        GROUP_NAME,
        "count_java_op_op_w_user_b6a8b30584bb97a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6a8b30584bb97a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6a8b30584bb97a1)]
    fn native_b6a8b30584bb97a1(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6a8b30584bb97a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6a8b30584bb97a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6A8B30584BB97A1,
        GROUP_NAME,
        "count_rust_op_op_w_user_b6a8b30584bb97a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6a8b30584bb97a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6a8b30584bb97a1)]
    fn rust_b6a8b30584bb97a1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6a8b30584bb97a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6a8b30584bb97a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6A8B30584BB97A1,
        GROUP_NAME,
        "count_rust_op_op_w_user_b6a8b30584bb97a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6a8b30584bb97a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6a8b30584bb97a1)]
    fn reference_b6a8b30584bb97a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6a8b30584bb97a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2456d8903b9ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2456D8903B9EA83,
        GROUP_NAME,
        "count_java_param_property_s_s_b2456d8903b9ea83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2456d8903b9ea83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2456d8903b9ea83)]
    fn native_b2456d8903b9ea83(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2456d8903b9ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2456d8903b9ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2456D8903B9EA83,
        GROUP_NAME,
        "count_rust_param_property_s_s_b2456d8903b9ea83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2456d8903b9ea83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2456d8903b9ea83)]
    fn rust_b2456d8903b9ea83(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2456d8903b9ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2456d8903b9ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2456D8903B9EA83,
        GROUP_NAME,
        "count_rust_param_property_s_s_b2456d8903b9ea83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2456d8903b9ea83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2456d8903b9ea83)]
    fn reference_b2456d8903b9ea83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2456d8903b9ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bf8c6e6ce6d8b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BF8C6E6CE6D8B57,
        GROUP_NAME,
        "count_java_see_throws_exception_9bf8c6e6ce6d8b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bf8c6e6ce6d8b57)]
    fn native_9bf8c6e6ce6d8b57(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bf8c6e6ce6d8b57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bf8c6e6ce6d8b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BF8C6E6CE6D8B57,
        GROUP_NAME,
        "count_rust_see_throws_exception_9bf8c6e6ce6d8b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bf8c6e6ce6d8b57)]
    fn rust_9bf8c6e6ce6d8b57(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bf8c6e6ce6d8b57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bf8c6e6ce6d8b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BF8C6E6CE6D8B57,
        GROUP_NAME,
        "count_rust_see_throws_exception_9bf8c6e6ce6d8b57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bf8c6e6ce6d8b57)]
    fn reference_9bf8c6e6ce6d8b57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bf8c6e6ce6d8b57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ff33f8b11a16849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FF33F8B11A16849,
        GROUP_NAME,
        "count_java_org_apache_maven_maven_3ff33f8b11a16849"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ff33f8b11a16849)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ff33f8b11a16849)]
    fn native_3ff33f8b11a16849(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ff33f8b11a16849"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ff33f8b11a16849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FF33F8B11A16849,
        GROUP_NAME,
        "count_rust_org_apache_maven_maven_3ff33f8b11a16849"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ff33f8b11a16849)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ff33f8b11a16849)]
    fn rust_3ff33f8b11a16849(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ff33f8b11a16849"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ff33f8b11a16849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FF33F8B11A16849,
        GROUP_NAME,
        "count_rust_org_apache_maven_maven_3ff33f8b11a16849"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ff33f8b11a16849)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ff33f8b11a16849)]
    fn reference_3ff33f8b11a16849(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ff33f8b11a16849"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d30a479b2af7698a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D30A479B2AF7698A,
        GROUP_NAME,
        "count_java_org_apache_maven_maven_d30a479b2af7698a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d30a479b2af7698a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d30a479b2af7698a)]
    fn native_d30a479b2af7698a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d30a479b2af7698a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d30a479b2af7698a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D30A479B2AF7698A,
        GROUP_NAME,
        "count_rust_org_apache_maven_maven_d30a479b2af7698a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d30a479b2af7698a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d30a479b2af7698a)]
    fn rust_d30a479b2af7698a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d30a479b2af7698a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d30a479b2af7698a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D30A479B2AF7698A,
        GROUP_NAME,
        "count_rust_org_apache_maven_maven_d30a479b2af7698a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d30a479b2af7698a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d30a479b2af7698a)]
    fn reference_d30a479b2af7698a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d30a479b2af7698a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_535baa1dd9e552f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_535BAA1DD9E552F0,
        GROUP_NAME,
        "count_java_address_article_aside_base_535baa1dd9e552f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_535baa1dd9e552f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_535baa1dd9e552f0)]
    fn native_535baa1dd9e552f0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_535baa1dd9e552f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_535baa1dd9e552f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_535BAA1DD9E552F0,
        GROUP_NAME,
        "count_rust_address_article_aside_base_535baa1dd9e552f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_535baa1dd9e552f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_535baa1dd9e552f0)]
    fn rust_535baa1dd9e552f0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_535baa1dd9e552f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_535baa1dd9e552f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_535BAA1DD9E552F0,
        GROUP_NAME,
        "count_rust_address_article_aside_base_535baa1dd9e552f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_535baa1dd9e552f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_535baa1dd9e552f0)]
    fn reference_535baa1dd9e552f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_535baa1dd9e552f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed58b139be2a7197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED58B139BE2A7197,
        GROUP_NAME,
        "count_java_script_pre_style_textarea_ed58b139be2a7197"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed58b139be2a7197)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed58b139be2a7197)]
    fn native_ed58b139be2a7197(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed58b139be2a7197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed58b139be2a7197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED58B139BE2A7197,
        GROUP_NAME,
        "count_rust_script_pre_style_textarea_ed58b139be2a7197"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed58b139be2a7197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed58b139be2a7197)]
    fn rust_ed58b139be2a7197(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed58b139be2a7197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed58b139be2a7197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED58B139BE2A7197,
        GROUP_NAME,
        "count_rust_script_pre_style_textarea_ed58b139be2a7197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed58b139be2a7197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed58b139be2a7197)]
    fn reference_ed58b139be2a7197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed58b139be2a7197"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2aa14e335fe9e58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2AA14E335FE9E58,
        GROUP_NAME,
        "count_java_java_javax_accessibility_jav_a2aa14e335fe9e58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2aa14e335fe9e58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2aa14e335fe9e58)]
    fn native_a2aa14e335fe9e58(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2aa14e335fe9e58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2aa14e335fe9e58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2AA14E335FE9E58,
        GROUP_NAME,
        "count_rust_java_javax_accessibility_jav_a2aa14e335fe9e58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2aa14e335fe9e58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2aa14e335fe9e58)]
    fn rust_a2aa14e335fe9e58(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2aa14e335fe9e58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2aa14e335fe9e58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2AA14E335FE9E58,
        GROUP_NAME,
        "count_rust_java_javax_accessibility_jav_a2aa14e335fe9e58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2aa14e335fe9e58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2aa14e335fe9e58)]
    fn reference_a2aa14e335fe9e58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2aa14e335fe9e58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf6c5ede78661fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF6C5EDE78661FC9,
        GROUP_NAME,
        "count_java_b_http_https_file_cf6c5ede78661fc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf6c5ede78661fc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf6c5ede78661fc9)]
    fn native_cf6c5ede78661fc9(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf6c5ede78661fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf6c5ede78661fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF6C5EDE78661FC9,
        GROUP_NAME,
        "count_rust_b_http_https_file_cf6c5ede78661fc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf6c5ede78661fc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf6c5ede78661fc9)]
    fn rust_cf6c5ede78661fc9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf6c5ede78661fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf6c5ede78661fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF6C5EDE78661FC9,
        GROUP_NAME,
        "count_rust_b_http_https_file_cf6c5ede78661fc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf6c5ede78661fc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf6c5ede78661fc9)]
    fn reference_cf6c5ede78661fc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf6c5ede78661fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf9d7da499feaeb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF9D7DA499FEAEB9,
        GROUP_NAME,
        "count_java_bfile_a_za_z_bf9d7da499feaeb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf9d7da499feaeb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf9d7da499feaeb9)]
    fn native_bf9d7da499feaeb9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf9d7da499feaeb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf9d7da499feaeb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF9D7DA499FEAEB9,
        GROUP_NAME,
        "count_rust_bfile_a_za_z_bf9d7da499feaeb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf9d7da499feaeb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf9d7da499feaeb9)]
    fn rust_bf9d7da499feaeb9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf9d7da499feaeb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf9d7da499feaeb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF9D7DA499FEAEB9,
        GROUP_NAME,
        "count_rust_bfile_a_za_z_bf9d7da499feaeb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf9d7da499feaeb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf9d7da499feaeb9)]
    fn reference_bf9d7da499feaeb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf9d7da499feaeb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10af2b6ef14efc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10AF2B6EF14EFC7D,
        GROUP_NAME,
        "count_java_s_xmx_d_ggmmkk_10af2b6ef14efc7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10af2b6ef14efc7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10af2b6ef14efc7d)]
    fn native_10af2b6ef14efc7d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10af2b6ef14efc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10af2b6ef14efc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10AF2B6EF14EFC7D,
        GROUP_NAME,
        "count_rust_s_xmx_d_ggmmkk_10af2b6ef14efc7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10af2b6ef14efc7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10af2b6ef14efc7d)]
    fn rust_10af2b6ef14efc7d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10af2b6ef14efc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10af2b6ef14efc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10AF2B6EF14EFC7D,
        GROUP_NAME,
        "count_rust_s_xmx_d_ggmmkk_10af2b6ef14efc7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10af2b6ef14efc7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10af2b6ef14efc7d)]
    fn reference_10af2b6ef14efc7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10af2b6ef14efc7d"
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
                criterion::BenchmarkId::new(NATIVE_892D704F465DCA18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_892d704f465dca18(regime);
                    bencher.iter(|| native_892d704f465dca18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_892D704F465DCA18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_892d704f465dca18(regime);
                    bencher.iter(|| rust_892d704f465dca18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_892D704F465DCA18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_892d704f465dca18(regime);
                    bencher.iter(|| reference_892d704f465dca18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68A4CD8A5544AA6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68a4cd8a5544aa6c(regime);
                    bencher.iter(|| native_68a4cd8a5544aa6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A4CD8A5544AA6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a4cd8a5544aa6c(regime);
                    bencher.iter(|| rust_68a4cd8a5544aa6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A4CD8A5544AA6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a4cd8a5544aa6c(regime);
                    bencher.iter(|| reference_68a4cd8a5544aa6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DE2C8F799902121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4de2c8f799902121(regime);
                    bencher.iter(|| native_4de2c8f799902121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DE2C8F799902121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4de2c8f799902121(regime);
                    bencher.iter(|| rust_4de2c8f799902121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DE2C8F799902121.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4de2c8f799902121(regime);
                    bencher.iter(|| reference_4de2c8f799902121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D56BA69B18F87921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d56ba69b18f87921(regime);
                    bencher.iter(|| native_d56ba69b18f87921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D56BA69B18F87921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d56ba69b18f87921(regime);
                    bencher.iter(|| rust_d56ba69b18f87921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D56BA69B18F87921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d56ba69b18f87921(regime);
                    bencher.iter(|| reference_d56ba69b18f87921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC8DE5F781153313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc8de5f781153313(regime);
                    bencher.iter(|| native_cc8de5f781153313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC8DE5F781153313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc8de5f781153313(regime);
                    bencher.iter(|| rust_cc8de5f781153313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC8DE5F781153313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc8de5f781153313(regime);
                    bencher.iter(|| reference_cc8de5f781153313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96B4980DB12FB1DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96b4980db12fb1dc(regime);
                    bencher.iter(|| native_96b4980db12fb1dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96B4980DB12FB1DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96b4980db12fb1dc(regime);
                    bencher.iter(|| rust_96b4980db12fb1dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96B4980DB12FB1DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96b4980db12fb1dc(regime);
                    bencher.iter(|| reference_96b4980db12fb1dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_489DF04A65600D78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_489df04a65600d78(regime);
                    bencher.iter(|| native_489df04a65600d78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_489DF04A65600D78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_489df04a65600d78(regime);
                    bencher.iter(|| rust_489df04a65600d78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_489DF04A65600D78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_489df04a65600d78(regime);
                    bencher.iter(|| reference_489df04a65600d78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A03775B1F9B91F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a03775b1f9b91f5(regime);
                    bencher.iter(|| native_5a03775b1f9b91f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A03775B1F9B91F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a03775b1f9b91f5(regime);
                    bencher.iter(|| rust_5a03775b1f9b91f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A03775B1F9B91F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a03775b1f9b91f5(regime);
                    bencher.iter(|| reference_5a03775b1f9b91f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FC53B359CB0E358.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fc53b359cb0e358(regime);
                    bencher.iter(|| native_4fc53b359cb0e358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FC53B359CB0E358.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fc53b359cb0e358(regime);
                    bencher.iter(|| rust_4fc53b359cb0e358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FC53B359CB0E358.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fc53b359cb0e358(regime);
                    bencher.iter(|| reference_4fc53b359cb0e358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8996D6ADF7990408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8996d6adf7990408(regime);
                    bencher.iter(|| native_8996d6adf7990408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8996D6ADF7990408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8996d6adf7990408(regime);
                    bencher.iter(|| rust_8996d6adf7990408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8996D6ADF7990408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8996d6adf7990408(regime);
                    bencher.iter(|| reference_8996d6adf7990408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E78F265CB595A71B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e78f265cb595a71b(regime);
                    bencher.iter(|| native_e78f265cb595a71b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E78F265CB595A71B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e78f265cb595a71b(regime);
                    bencher.iter(|| rust_e78f265cb595a71b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E78F265CB595A71B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e78f265cb595a71b(regime);
                    bencher.iter(|| reference_e78f265cb595a71b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9242314046702CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9242314046702cf(regime);
                    bencher.iter(|| native_a9242314046702cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9242314046702CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9242314046702cf(regime);
                    bencher.iter(|| rust_a9242314046702cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9242314046702CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9242314046702cf(regime);
                    bencher.iter(|| reference_a9242314046702cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C38E566AF59EAEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c38e566af59eaea(regime);
                    bencher.iter(|| native_6c38e566af59eaea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C38E566AF59EAEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c38e566af59eaea(regime);
                    bencher.iter(|| rust_6c38e566af59eaea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C38E566AF59EAEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c38e566af59eaea(regime);
                    bencher.iter(|| reference_6c38e566af59eaea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FB71D8F80E34B62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fb71d8f80e34b62(regime);
                    bencher.iter(|| native_9fb71d8f80e34b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FB71D8F80E34B62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fb71d8f80e34b62(regime);
                    bencher.iter(|| rust_9fb71d8f80e34b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB71D8F80E34B62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb71d8f80e34b62(regime);
                    bencher.iter(|| reference_9fb71d8f80e34b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B789F6B97377F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b789f6b97377f1a(regime);
                    bencher.iter(|| native_7b789f6b97377f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B789F6B97377F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b789f6b97377f1a(regime);
                    bencher.iter(|| rust_7b789f6b97377f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B789F6B97377F1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b789f6b97377f1a(regime);
                    bencher.iter(|| reference_7b789f6b97377f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83E621FB62886DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83e621fb62886df6(regime);
                    bencher.iter(|| native_83e621fb62886df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83E621FB62886DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83e621fb62886df6(regime);
                    bencher.iter(|| rust_83e621fb62886df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83E621FB62886DF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83e621fb62886df6(regime);
                    bencher.iter(|| reference_83e621fb62886df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54EC07315AD54ACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54ec07315ad54acd(regime);
                    bencher.iter(|| native_54ec07315ad54acd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54EC07315AD54ACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54ec07315ad54acd(regime);
                    bencher.iter(|| rust_54ec07315ad54acd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54EC07315AD54ACD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54ec07315ad54acd(regime);
                    bencher.iter(|| reference_54ec07315ad54acd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31785ECBF98650EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31785ecbf98650ef(regime);
                    bencher.iter(|| native_31785ecbf98650ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31785ECBF98650EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31785ecbf98650ef(regime);
                    bencher.iter(|| rust_31785ecbf98650ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31785ECBF98650EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31785ecbf98650ef(regime);
                    bencher.iter(|| reference_31785ecbf98650ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29DCAD34EA333137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29dcad34ea333137(regime);
                    bencher.iter(|| native_29dcad34ea333137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29DCAD34EA333137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29dcad34ea333137(regime);
                    bencher.iter(|| rust_29dcad34ea333137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29DCAD34EA333137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29dcad34ea333137(regime);
                    bencher.iter(|| reference_29dcad34ea333137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FCF1B2CA9390F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fcf1b2ca9390f51(regime);
                    bencher.iter(|| native_3fcf1b2ca9390f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FCF1B2CA9390F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fcf1b2ca9390f51(regime);
                    bencher.iter(|| rust_3fcf1b2ca9390f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FCF1B2CA9390F51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fcf1b2ca9390f51(regime);
                    bencher.iter(|| reference_3fcf1b2ca9390f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E713036E374AECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e713036e374aecc(regime);
                    bencher.iter(|| native_4e713036e374aecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E713036E374AECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e713036e374aecc(regime);
                    bencher.iter(|| rust_4e713036e374aecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E713036E374AECC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e713036e374aecc(regime);
                    bencher.iter(|| reference_4e713036e374aecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6A8B30584BB97A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6a8b30584bb97a1(regime);
                    bencher.iter(|| native_b6a8b30584bb97a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6A8B30584BB97A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6a8b30584bb97a1(regime);
                    bencher.iter(|| rust_b6a8b30584bb97a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6A8B30584BB97A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6a8b30584bb97a1(regime);
                    bencher.iter(|| reference_b6a8b30584bb97a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2456D8903B9EA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2456d8903b9ea83(regime);
                    bencher.iter(|| native_b2456d8903b9ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2456D8903B9EA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2456d8903b9ea83(regime);
                    bencher.iter(|| rust_b2456d8903b9ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2456D8903B9EA83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2456d8903b9ea83(regime);
                    bencher.iter(|| reference_b2456d8903b9ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BF8C6E6CE6D8B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bf8c6e6ce6d8b57(regime);
                    bencher.iter(|| native_9bf8c6e6ce6d8b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BF8C6E6CE6D8B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bf8c6e6ce6d8b57(regime);
                    bencher.iter(|| rust_9bf8c6e6ce6d8b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BF8C6E6CE6D8B57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bf8c6e6ce6d8b57(regime);
                    bencher.iter(|| reference_9bf8c6e6ce6d8b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FF33F8B11A16849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ff33f8b11a16849(regime);
                    bencher.iter(|| native_3ff33f8b11a16849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FF33F8B11A16849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ff33f8b11a16849(regime);
                    bencher.iter(|| rust_3ff33f8b11a16849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FF33F8B11A16849.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ff33f8b11a16849(regime);
                    bencher.iter(|| reference_3ff33f8b11a16849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D30A479B2AF7698A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d30a479b2af7698a(regime);
                    bencher.iter(|| native_d30a479b2af7698a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D30A479B2AF7698A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d30a479b2af7698a(regime);
                    bencher.iter(|| rust_d30a479b2af7698a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D30A479B2AF7698A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d30a479b2af7698a(regime);
                    bencher.iter(|| reference_d30a479b2af7698a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_535BAA1DD9E552F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_535baa1dd9e552f0(regime);
                    bencher.iter(|| native_535baa1dd9e552f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_535BAA1DD9E552F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_535baa1dd9e552f0(regime);
                    bencher.iter(|| rust_535baa1dd9e552f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_535BAA1DD9E552F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_535baa1dd9e552f0(regime);
                    bencher.iter(|| reference_535baa1dd9e552f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED58B139BE2A7197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed58b139be2a7197(regime);
                    bencher.iter(|| native_ed58b139be2a7197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED58B139BE2A7197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed58b139be2a7197(regime);
                    bencher.iter(|| rust_ed58b139be2a7197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED58B139BE2A7197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed58b139be2a7197(regime);
                    bencher.iter(|| reference_ed58b139be2a7197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2AA14E335FE9E58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2aa14e335fe9e58(regime);
                    bencher.iter(|| native_a2aa14e335fe9e58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2AA14E335FE9E58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2aa14e335fe9e58(regime);
                    bencher.iter(|| rust_a2aa14e335fe9e58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2AA14E335FE9E58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2aa14e335fe9e58(regime);
                    bencher.iter(|| reference_a2aa14e335fe9e58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF6C5EDE78661FC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf6c5ede78661fc9(regime);
                    bencher.iter(|| native_cf6c5ede78661fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF6C5EDE78661FC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf6c5ede78661fc9(regime);
                    bencher.iter(|| rust_cf6c5ede78661fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF6C5EDE78661FC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf6c5ede78661fc9(regime);
                    bencher.iter(|| reference_cf6c5ede78661fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF9D7DA499FEAEB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf9d7da499feaeb9(regime);
                    bencher.iter(|| native_bf9d7da499feaeb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF9D7DA499FEAEB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf9d7da499feaeb9(regime);
                    bencher.iter(|| rust_bf9d7da499feaeb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF9D7DA499FEAEB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf9d7da499feaeb9(regime);
                    bencher.iter(|| reference_bf9d7da499feaeb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10AF2B6EF14EFC7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10af2b6ef14efc7d(regime);
                    bencher.iter(|| native_10af2b6ef14efc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10AF2B6EF14EFC7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10af2b6ef14efc7d(regime);
                    bencher.iter(|| rust_10af2b6ef14efc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10AF2B6EF14EFC7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10af2b6ef14efc7d(regime);
                    bencher.iter(|| reference_10af2b6ef14efc7d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_892D704F465DCA18 , RUST_892D704F465DCA18 , REFERENCE_892D704F465DCA18 , NATIVE_68A4CD8A5544AA6C , RUST_68A4CD8A5544AA6C , REFERENCE_68A4CD8A5544AA6C , NATIVE_4DE2C8F799902121 , RUST_4DE2C8F799902121 , REFERENCE_4DE2C8F799902121 , NATIVE_D56BA69B18F87921 , RUST_D56BA69B18F87921 , REFERENCE_D56BA69B18F87921 , NATIVE_CC8DE5F781153313 , RUST_CC8DE5F781153313 , REFERENCE_CC8DE5F781153313 , NATIVE_96B4980DB12FB1DC , RUST_96B4980DB12FB1DC , REFERENCE_96B4980DB12FB1DC , NATIVE_489DF04A65600D78 , RUST_489DF04A65600D78 , REFERENCE_489DF04A65600D78 , NATIVE_5A03775B1F9B91F5 , RUST_5A03775B1F9B91F5 , REFERENCE_5A03775B1F9B91F5 , NATIVE_4FC53B359CB0E358 , RUST_4FC53B359CB0E358 , REFERENCE_4FC53B359CB0E358 , NATIVE_8996D6ADF7990408 , RUST_8996D6ADF7990408 , REFERENCE_8996D6ADF7990408 , NATIVE_E78F265CB595A71B , RUST_E78F265CB595A71B , REFERENCE_E78F265CB595A71B , NATIVE_A9242314046702CF , RUST_A9242314046702CF , REFERENCE_A9242314046702CF , NATIVE_6C38E566AF59EAEA , RUST_6C38E566AF59EAEA , REFERENCE_6C38E566AF59EAEA , NATIVE_9FB71D8F80E34B62 , RUST_9FB71D8F80E34B62 , REFERENCE_9FB71D8F80E34B62 , NATIVE_7B789F6B97377F1A , RUST_7B789F6B97377F1A , REFERENCE_7B789F6B97377F1A , NATIVE_83E621FB62886DF6 , RUST_83E621FB62886DF6 , REFERENCE_83E621FB62886DF6 , NATIVE_54EC07315AD54ACD , RUST_54EC07315AD54ACD , REFERENCE_54EC07315AD54ACD , NATIVE_31785ECBF98650EF , RUST_31785ECBF98650EF , REFERENCE_31785ECBF98650EF , NATIVE_29DCAD34EA333137 , RUST_29DCAD34EA333137 , REFERENCE_29DCAD34EA333137 , NATIVE_3FCF1B2CA9390F51 , RUST_3FCF1B2CA9390F51 , REFERENCE_3FCF1B2CA9390F51 , NATIVE_4E713036E374AECC , RUST_4E713036E374AECC , REFERENCE_4E713036E374AECC , NATIVE_B6A8B30584BB97A1 , RUST_B6A8B30584BB97A1 , REFERENCE_B6A8B30584BB97A1 , NATIVE_B2456D8903B9EA83 , RUST_B2456D8903B9EA83 , REFERENCE_B2456D8903B9EA83 , NATIVE_9BF8C6E6CE6D8B57 , RUST_9BF8C6E6CE6D8B57 , REFERENCE_9BF8C6E6CE6D8B57 , NATIVE_3FF33F8B11A16849 , RUST_3FF33F8B11A16849 , REFERENCE_3FF33F8B11A16849 , NATIVE_D30A479B2AF7698A , RUST_D30A479B2AF7698A , REFERENCE_D30A479B2AF7698A , NATIVE_535BAA1DD9E552F0 , RUST_535BAA1DD9E552F0 , REFERENCE_535BAA1DD9E552F0 , NATIVE_ED58B139BE2A7197 , RUST_ED58B139BE2A7197 , REFERENCE_ED58B139BE2A7197 , NATIVE_A2AA14E335FE9E58 , RUST_A2AA14E335FE9E58 , REFERENCE_A2AA14E335FE9E58 , NATIVE_CF6C5EDE78661FC9 , RUST_CF6C5EDE78661FC9 , REFERENCE_CF6C5EDE78661FC9 , NATIVE_BF9D7DA499FEAEB9 , RUST_BF9D7DA499FEAEB9 , REFERENCE_BF9D7DA499FEAEB9 , NATIVE_10AF2B6EF14EFC7D , RUST_10AF2B6EF14EFC7D , REFERENCE_10AF2B6EF14EFC7D] , } , } ,);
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
