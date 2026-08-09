//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_003";
regexity::regex!(
    Native0,
    "^(Java-EurekaClient|Java-EurekaClient-Replication|HTTPClient|lua-resty-http)\\/v?(\\d+)\\.(\\d+)\\.?(\\d*)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(Java-EurekaClient|Java-EurekaClient-Replication|HTTPClient|lua-resty-http)\\/v?(\\d+)\\.(\\d+)\\.?(\\d*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(talk|teli|topl|tosh|up.b|upg1|utst|v400|v750|veri|vk\\-v|vk40|vk50|vk52|vk53|vm40|vx98|virg|vertu|vite|voda|vulc|w3c |w3c\\-|wapj|wapp|wapu|wapm|wig |wapi|wapr|wapv|wapy|wapa|waps|wapt|winc|winw|wonu|x700|xda2|xdag|yas\\-|your|zte\\-|zeto|aste|audi|avan|blaz|brew|brvw|bumb|ccwa|cell|cldc|cmd\\-|dang|eml2|fetc|hipt|http|ibro|idea|ikom|ipaq|jbro|jemu|jigs|keji|kyoc|kyok|libw|m\\-cr|midp|mmef|moto|mwbp|mywa|newt|nok6|o2im|pant|pdxg|play|pluc|port|prox|rozo|sama|seri|smal|symb|treo|upsi|vx52|vx53|vx60|vx61|vx70|vx80|vx81|vx83|vx85|wap\\-|webc|whit|wmlb|xda\\-|xda_)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(talk|teli|topl|tosh|up.b|upg1|utst|v400|v750|veri|vk\\-v|vk40|vk50|vk52|vk53|vm40|vx98|virg|vertu|vite|voda|vulc|w3c |w3c\\-|wapj|wapp|wapu|wapm|wig |wapi|wapr|wapv|wapy|wapa|waps|wapt|winc|winw|wonu|x700|xda2|xdag|yas\\-|your|zte\\-|zeto|aste|audi|avan|blaz|brew|brvw|bumb|ccwa|cell|cldc|cmd\\-|dang|eml2|fetc|hipt|http|ibro|idea|ikom|ipaq|jbro|jemu|jigs|keji|kyoc|kyok|libw|m\\-cr|midp|mmef|moto|mwbp|mywa|newt|nok6|o2im|pant|pdxg|play|pluc|port|prox|rozo|sama|seri|smal|symb|treo|upsi|vx52|vx53|vx60|vx61|vx70|vx80|vx81|vx83|vx85|wap\\-|webc|whit|wmlb|xda\\-|xda_)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(AntennaPod|WMPlayer|Zune|Podkicker|Radio|ExoPlayerDemo|Overcast|PocketTunes|NSPlayer|okhttp|DoggCatcher|QuickNews|QuickTime|Peapod|Podcasts|GoldenPod|VLC|Spotify|Miro|MediaGo|Juice|iPodder|gPodder|Banshee)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(AntennaPod|WMPlayer|Zune|Podkicker|Radio|ExoPlayerDemo|Overcast|PocketTunes|NSPlayer|okhttp|DoggCatcher|QuickNews|QuickTime|Peapod|Podcasts|GoldenPod|VLC|Spotify|Miro|MediaGo|Juice|iPodder|gPodder|Banshee)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(1207|3gso|4thp|501i|502i|503i|504i|505i|506i|6310|6590|770s|802s|a wa|acer|acs\\-|airn|alav|asus|attw|au\\-m|aur |aus |abac|acoo|aiko|alco|alca|amoi|anex|anny|anyw|aptu|arch|argo|bmobile|bell|bird|bw\\-n|bw\\-u|beck|benq|bilb|blac|c55/|cdm\\-|chtm|capi|comp|cond|dall|dbte|dc\\-s|dica|ds\\-d|ds12|dait|devi|dmob|doco|dopo|dorado|el(?:38|39|48|49|50|55|58|68)|el[3456]\\d{2}dual|erk0|esl8|ex300|ez40|ez60|ez70|ezos|ezze|elai|emul|eric|ezwa|fake|fly\\-|fly_|g\\-mo|g1 u|g560|gf\\-5|grun|gene|go.w|good|grad|hcit|hd\\-m|hd\\-p|hd\\-t|hei\\-|hp i|hpip|hs\\-c|htc |htc\\-|htca|htcg)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(1207|3gso|4thp|501i|502i|503i|504i|505i|506i|6310|6590|770s|802s|a wa|acer|acs\\-|airn|alav|asus|attw|au\\-m|aur |aus |abac|acoo|aiko|alco|alca|amoi|anex|anny|anyw|aptu|arch|argo|bmobile|bell|bird|bw\\-n|bw\\-u|beck|benq|bilb|blac|c55/|cdm\\-|chtm|capi|comp|cond|dall|dbte|dc\\-s|dica|ds\\-d|ds12|dait|devi|dmob|doco|dopo|dorado|el(?:38|39|48|49|50|55|58|68)|el[3456]\\d{2}dual|erk0|esl8|ex300|ez40|ez60|ez70|ezos|ezze|elai|emul|eric|ezwa|fake|fly\\-|fly_|g\\-mo|g1 u|g560|gf\\-5|grun|gene|go.w|good|grad|hcit|hd\\-m|hd\\-p|hd\\-t|hei\\-|hp i|hpip|hs\\-c|htc |htc\\-|htca|htcg)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(//|[^/?])+", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(//|[^/?])+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-z0-9*]+ (OK|NO|BAD|BYE)(.*)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-z0-9*]+ (OK|NO|BAD|BYE)(.*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[^\\s\"']+(\\s+|$)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[^\\s\"']+(\\s+|$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\d+-(?:autosave|revision)-v(\\d+)$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^\\d+-(?:autosave|revision)-v(\\d+)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\d{4}-W(0[1-9]|[1-4][0-9]|5[0-3])$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^\\d{4}-W(0[1-9]|[1-4][0-9]|5[0-3])$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^([^<>{}]|<br \\/>)*$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^([^<>{}]|<br \\/>)*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[ \\t]*(Facter.add|Puppet\\.runtime\\[:facter\\].add)\\(['\"](.*?)['\"]\\)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[ \\t]*(Facter.add|Puppet\\.runtime\\[:facter\\].add)\\(['\"](.*?)['\"]\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[ \\t]*(?:Puppet::Parser::Functions::)?newfunction[ \\t]*\\([ \\t]*:(.*?)[ \\t]*,[ \\t]*:type[ \\t]*=>[ \\t]*(:rvalue|:lvalue)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[ \\t]*(?:Puppet::Parser::Functions::)?newfunction[ \\t]*\\([ \\t]*:(.*?)[ \\t]*,[ \\t]*:type[ \\t]*=>[ \\t]*(:rvalue|:lvalue)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\s*((`{3,}|~{3,}))", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\s*((`{3,}|~{3,}))", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*((\\[)(deprecated|unsafe|console|heap|manualfree|typedef|live|inline|flag|ref_only|direct_array_access|callconv)(\\]))",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\s*((\\[)(deprecated|unsafe|console|heap|manualfree|typedef|live|inline|flag|ref_only|direct_array_access|callconv)(\\]))",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i:^\\s*(drop)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view))",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i:^\\s*(drop)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i:^\\s*(alter)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|proc(edure)?|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i:^\\s*(alter)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|proc(edure)?|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s*([A-Z][-A-Za-z]*-([Bb]y|[Tt]o)|C[Cc]|(Clos|Fix)es): ",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\s*([A-Z][-A-Za-z]*-([Bb]y|[Tt]o)|C[Cc]|(Clos|Fix)es): ",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*(ifn?def|endif)::", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*(ifn?def|endif)::", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A\\s*(def\\s|end)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A\\s*(def\\s|end)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\s*(--|INSERT\\s)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\s*(--|INSERT\\s)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*(insert|replace)\\s", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*(insert|replace)\\s", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*(TODO|FIXME):\\s*", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*(TODO|FIXME):\\s*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*(Classes|Methods|Lines):\\s+(\\d+\\.\\d+%\\s*\\([\\d\\/\\s]*\\))\\s*$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*(Classes|Methods|Lines):\\s+(\\d+\\.\\d+%\\s*\\([\\d\\/\\s]*\\))\\s*$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*(insert|delete|update|replace)\\s",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*(insert|delete|update|replace)\\s",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*(create|alter|truncate|drop)\\s",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\s*(create|alter|truncate|drop)\\s",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\A\\s*(==|>=|>|<=|<|!=)\\s*(.*)\\z",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\A\\s*(==|>=|>|<=|<|!=)\\s*(.*)\\z",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*((mod|base).)?config +[^=].*",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s*((mod|base).)?config +[^=].*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*\"?(SET|INSERT|UPDATE|DELETE|REPLACE|CREATE|DROP|TRUNCATE|LOAD|COPY|ALTER|RENAME|GRANT|REVOKE|LOCK|UNLOCK|REINDEX|MERGE)\\s",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*\"?(SET|INSERT|UPDATE|DELETE|REPLACE|CREATE|DROP|TRUNCATE|LOAD|COPY|ALTER|RENAME|GRANT|REVOKE|LOCK|UNLOCK|REINDEX|MERGE)\\s",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\s*\\(?\\s*(select|show|explain|describe|desc|checksum)\\s",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\s*\\(?\\s*(select|show|explain|describe|desc|checksum)\\s",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*(?:\\r\\n|\\r|\\n)?$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*(?:\\r\\n|\\r|\\n)?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*`((cell)?define|default_(decay_time|nettype|trireg_strength)|delay_mode_(path|unit|zero)|ifdef|include|end(if|celldefine)|else|(no)?unconnected_drive|resetall|timescale|undef)\\b",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^\\s*`((cell)?define|default_(decay_time|nettype|trireg_strength)|delay_mode_(path|unit|zero)|ifdef|include|end(if|celldefine)|else|(no)?unconnected_drive|resetall|timescale|undef)\\b",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\s*#FASTLY\\s+(deliver|error|fetch|hash|hit|log|miss|pass|recv)\\s*$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\s*#FASTLY\\s+(deliver|error|fetch|hash|hit|log|miss|pass|recv)\\s*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9564usize,
        id: "5e5ff0c46f48566d",
        pattern: "^(Java-EurekaClient|Java-EurekaClient-Replication|HTTPClient|lua-resty-http)\\/v?(\\d+)\\.(\\d+)\\.?(\\d*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10264usize,
        id: "3fb29c0a56e28d6d",
        pattern: "^(talk|teli|topl|tosh|up.b|upg1|utst|v400|v750|veri|vk\\-v|vk40|vk50|vk52|vk53|vm40|vx98|virg|vertu|vite|voda|vulc|w3c |w3c\\-|wapj|wapp|wapu|wapm|wig |wapi|wapr|wapv|wapy|wapa|waps|wapt|winc|winw|wonu|x700|xda2|xdag|yas\\-|your|zte\\-|zeto|aste|audi|avan|blaz|brew|brvw|bumb|ccwa|cell|cldc|cmd\\-|dang|eml2|fetc|hipt|http|ibro|idea|ikom|ipaq|jbro|jemu|jigs|keji|kyoc|kyok|libw|m\\-cr|midp|mmef|moto|mwbp|mywa|newt|nok6|o2im|pant|pdxg|play|pluc|port|prox|rozo|sama|seri|smal|symb|treo|upsi|vx52|vx53|vx60|vx61|vx70|vx80|vx81|vx83|vx85|wap\\-|webc|whit|wmlb|xda\\-|xda_)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9532usize,
        id: "a30cb05868008f48",
        pattern: "^(AntennaPod|WMPlayer|Zune|Podkicker|Radio|ExoPlayerDemo|Overcast|PocketTunes|NSPlayer|okhttp|DoggCatcher|QuickNews|QuickTime|Peapod|Podcasts|GoldenPod|VLC|Spotify|Miro|MediaGo|Juice|iPodder|gPodder|Banshee)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 8976usize,
        id: "e6a7ec3016f75421",
        pattern: "^(1207|3gso|4thp|501i|502i|503i|504i|505i|506i|6310|6590|770s|802s|a wa|acer|acs\\-|airn|alav|asus|attw|au\\-m|aur |aus |abac|acoo|aiko|alco|alca|amoi|anex|anny|anyw|aptu|arch|argo|bmobile|bell|bird|bw\\-n|bw\\-u|beck|benq|bilb|blac|c55/|cdm\\-|chtm|capi|comp|cond|dall|dbte|dc\\-s|dica|ds\\-d|ds12|dait|devi|dmob|doco|dopo|dorado|el(?:38|39|48|49|50|55|58|68)|el[3456]\\d{2}dual|erk0|esl8|ex300|ez40|ez60|ez70|ezos|ezze|elai|emul|eric|ezwa|fake|fly\\-|fly_|g\\-mo|g1 u|g560|gf\\-5|grun|gene|go.w|good|grad|hcit|hd\\-m|hd\\-p|hd\\-t|hei\\-|hp i|hpip|hs\\-c|htc |htc\\-|htca|htcg)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 8964usize,
        id: "03fe2da1ba6bf82f",
        pattern: "^(//|[^/?])+",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/RouteUrlGenerator.php",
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
        index: 11439usize,
        id: "965ec174d9842908",
        pattern: "^[a-z0-9*]+ (OK|NO|BAD|BYE)(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11392usize,
        id: "ea75593734d3ebab",
        pattern: "^[^\\s\"']+(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 11968usize,
        id: "e68e3ec3578ff23b",
        pattern: "^\\d+-(?:autosave|revision)-v(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/revision.php",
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
        index: 11993usize,
        id: "16b430688e7cbd44",
        pattern: "^\\d{4}-W(0[1-9]|[1-4][0-9]|5[0-3])$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Validator/Constraints/Week.php",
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
        index: 9793usize,
        id: "680994b246404e33",
        pattern: "^([^<>{}]|<br \\/>)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 10920usize,
        id: "097af9be36ec985f",
        pattern: "^[ \\t]*(Facter.add|Puppet\\.runtime\\[:facter\\].add)\\(['\"](.*?)['\"]\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 10919usize,
        id: "d72e22d37a22dd4e",
        pattern: "^[ \\t]*(?:Puppet::Parser::Functions::)?newfunction[ \\t]*\\([ \\t]*:(.*?)[ \\t]*,[ \\t]*:type[ \\t]*=>[ \\t]*(:rvalue|:lvalue)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 12043usize,
        id: "b5941234f21069f6",
        pattern: "^\\s*((`{3,}|~{3,}))",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
        index: 12042usize,
        id: "a0a12b5cfbabcc0e",
        pattern: "^\\s*((\\[)(deprecated|unsafe|console|heap|manualfree|typedef|live|inline|flag|ref_only|direct_array_access|callconv)(\\]))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
        index: 1613usize,
        id: "8188cec3dc174e83",
        pattern: "(?i:^\\s*(drop)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 1611usize,
        id: "5398ed6f91a7022b",
        pattern: "(?i:^\\s*(alter)\\s+(aggregate|conversion|database|domain|function|group|index|language|operator class|operator|proc(edure)?|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 12082usize,
        id: "f5fe77e0aefeb3be",
        pattern: "^\\s*([A-Z][-A-Za-z]*-([Bb]y|[Tt]o)|C[Cc]|(Clos|Fix)es): ",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 12112usize,
        id: "d636b9225865f386",
        pattern: "^\\s*(ifn?def|endif)::",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/Documentation/lint-gitlink.perl",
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
        index: 7194usize,
        id: "08eb63514a646a5f",
        pattern: "\\A\\s*(def\\s|end)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/commented_keyword.rb",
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
        index: 12045usize,
        id: "b8a41ab60ec498b3",
        pattern: "^\\s*(--|INSERT\\s)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Schema/SqliteSchemaState.php",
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
        index: 12115usize,
        id: "62ecc0f0b20bdf03",
        pattern: "^\\s*(insert|replace)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
        index: 12077usize,
        id: "7a50b31389dd7ee1",
        pattern: "^\\s*(TODO|FIXME):\\s*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/yard/docstring_parser.rb",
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
        index: 12076usize,
        id: "8a80b6abf26c7e61",
        pattern: "^\\s*(Classes|Methods|Lines):\\s+(\\d+\\.\\d+%\\s*\\([\\d\\/\\s]*\\))\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/.gitlab-ci/scripts/component-coverage-metrics.php",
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
        index: 12114usize,
        id: "7659a3eff68affd3",
        pattern: "^\\s*(insert|delete|update|replace)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
        index: 12109usize,
        id: "ee24774a61c24c4d",
        pattern: "^\\s*(create|alter|truncate|drop)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
        index: 7189usize,
        id: "db7b30d27b464248",
        pattern: "\\A\\s*(==|>=|>|<=|<|!=)\\s*(.*)\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Requirements.pm",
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
        index: 12044usize,
        id: "85bfb2a7d12e369c",
        pattern: "^\\s*((mod|base).)?config +[^=].*",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 12021usize,
        id: "d5e75095e2156f58",
        pattern: "^\\s*\"?(SET|INSERT|UPDATE|DELETE|REPLACE|CREATE|DROP|TRUNCATE|LOAD|COPY|ALTER|RENAME|GRANT|REVOKE|LOCK|UNLOCK|REINDEX|MERGE)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_driver.php",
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
        index: 12183usize,
        id: "bc2ddc7303ba380b",
        pattern: "^\\s*\\(?\\s*(select|show|explain|describe|desc|checksum)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/db/Db.php",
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
        index: 11315usize,
        id: "6c22ae6a86d1cba8",
        pattern: "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*(?:\\r\\n|\\r|\\n)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 12211usize,
        id: "9e575b65ade0dadb",
        pattern: "^\\s*`((cell)?define|default_(decay_time|nettype|trireg_strength)|delay_mode_(path|unit|zero)|ifdef|include|end(if|celldefine)|else|(no)?unconnected_drive|resetall|timescale|undef)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 12026usize,
        id: "87478f5c16601f0b",
        pattern: "^\\s*#FASTLY\\s+(deliver|error|fetch|hash|hit|log|miss|pass|recv)\\s*$",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
    fn setup_native_5e5ff0c46f48566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E5FF0C46F48566D,
        GROUP_NAME,
        "count_pcre_java_eurekaclient_java_eurek_5e5ff0c46f48566d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e5ff0c46f48566d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e5ff0c46f48566d)]
    fn native_5e5ff0c46f48566d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e5ff0c46f48566d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e5ff0c46f48566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E5FF0C46F48566D,
        GROUP_NAME,
        "count_rust_java_eurekaclient_java_eurek_5e5ff0c46f48566d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e5ff0c46f48566d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e5ff0c46f48566d)]
    fn rust_5e5ff0c46f48566d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e5ff0c46f48566d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e5ff0c46f48566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E5FF0C46F48566D,
        GROUP_NAME,
        "count_rust_java_eurekaclient_java_eurek_5e5ff0c46f48566d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e5ff0c46f48566d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e5ff0c46f48566d)]
    fn reference_5e5ff0c46f48566d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e5ff0c46f48566d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fb29c0a56e28d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FB29C0A56E28D6D,
        GROUP_NAME,
        "count_pcre_talk_teli_topl_tosh_3fb29c0a56e28d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fb29c0a56e28d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fb29c0a56e28d6d)]
    fn native_3fb29c0a56e28d6d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fb29c0a56e28d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fb29c0a56e28d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FB29C0A56E28D6D,
        GROUP_NAME,
        "count_rust_talk_teli_topl_tosh_3fb29c0a56e28d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fb29c0a56e28d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fb29c0a56e28d6d)]
    fn rust_3fb29c0a56e28d6d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fb29c0a56e28d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fb29c0a56e28d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FB29C0A56E28D6D,
        GROUP_NAME,
        "count_rust_talk_teli_topl_tosh_3fb29c0a56e28d6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fb29c0a56e28d6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fb29c0a56e28d6d)]
    fn reference_3fb29c0a56e28d6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fb29c0a56e28d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a30cb05868008f48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A30CB05868008F48,
        GROUP_NAME,
        "count_pcre_antennapod_wmplayer_zune_pod_a30cb05868008f48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a30cb05868008f48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a30cb05868008f48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a30cb05868008f48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a30cb05868008f48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a30cb05868008f48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a30cb05868008f48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a30cb05868008f48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a30cb05868008f48)]
    #[bench::space_run(args = (8usize), setup = setup_native_a30cb05868008f48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a30cb05868008f48)]
    #[bench::alternating(args = (10usize), setup = setup_native_a30cb05868008f48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a30cb05868008f48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a30cb05868008f48)]
    fn native_a30cb05868008f48(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a30cb05868008f48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a30cb05868008f48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A30CB05868008F48,
        GROUP_NAME,
        "count_rust_antennapod_wmplayer_zune_pod_a30cb05868008f48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a30cb05868008f48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a30cb05868008f48)]
    fn rust_a30cb05868008f48(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a30cb05868008f48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a30cb05868008f48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A30CB05868008F48,
        GROUP_NAME,
        "count_rust_antennapod_wmplayer_zune_pod_a30cb05868008f48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a30cb05868008f48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a30cb05868008f48)]
    fn reference_a30cb05868008f48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a30cb05868008f48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6a7ec3016f75421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6A7EC3016F75421,
        GROUP_NAME,
        "count_pcre_1207_3gso_4thp_501i_e6a7ec3016f75421"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6a7ec3016f75421)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6a7ec3016f75421)]
    fn native_e6a7ec3016f75421(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6a7ec3016f75421"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6a7ec3016f75421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6A7EC3016F75421,
        GROUP_NAME,
        "count_rust_1207_3gso_4thp_501i_e6a7ec3016f75421"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6a7ec3016f75421)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6a7ec3016f75421)]
    fn rust_e6a7ec3016f75421(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6a7ec3016f75421"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6a7ec3016f75421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6A7EC3016F75421,
        GROUP_NAME,
        "count_rust_1207_3gso_4thp_501i_e6a7ec3016f75421"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6a7ec3016f75421)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6a7ec3016f75421)]
    fn reference_e6a7ec3016f75421(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6a7ec3016f75421"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03fe2da1ba6bf82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03FE2DA1BA6BF82F,
        GROUP_NAME,
        "count_rust_pattern_03fe2da1ba6bf82f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03fe2da1ba6bf82f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03fe2da1ba6bf82f)]
    fn rust_03fe2da1ba6bf82f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03fe2da1ba6bf82f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03fe2da1ba6bf82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03FE2DA1BA6BF82F,
        GROUP_NAME,
        "count_rust_pattern_03fe2da1ba6bf82f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03fe2da1ba6bf82f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03fe2da1ba6bf82f)]
    fn reference_03fe2da1ba6bf82f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03fe2da1ba6bf82f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_965ec174d9842908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_965EC174D9842908,
        GROUP_NAME,
        "count_pcre_a_z0_9_ok_965ec174d9842908"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_965ec174d9842908)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_965ec174d9842908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_965ec174d9842908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_965ec174d9842908)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_965ec174d9842908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_965ec174d9842908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_965ec174d9842908)]
    #[bench::zero_run(args = (7usize), setup = setup_native_965ec174d9842908)]
    #[bench::space_run(args = (8usize), setup = setup_native_965ec174d9842908)]
    #[bench::newline_run(args = (9usize), setup = setup_native_965ec174d9842908)]
    #[bench::alternating(args = (10usize), setup = setup_native_965ec174d9842908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_965ec174d9842908)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_965ec174d9842908)]
    fn native_965ec174d9842908(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_965ec174d9842908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_965ec174d9842908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_965EC174D9842908,
        GROUP_NAME,
        "count_rust_a_z0_9_ok_965ec174d9842908"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_965ec174d9842908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_965ec174d9842908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_965ec174d9842908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_965ec174d9842908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_965ec174d9842908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_965ec174d9842908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_965ec174d9842908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_965ec174d9842908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_965ec174d9842908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_965ec174d9842908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_965ec174d9842908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_965ec174d9842908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_965ec174d9842908)]
    fn rust_965ec174d9842908(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_965ec174d9842908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_965ec174d9842908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_965EC174D9842908,
        GROUP_NAME,
        "count_rust_a_z0_9_ok_965ec174d9842908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_965ec174d9842908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_965ec174d9842908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_965ec174d9842908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_965ec174d9842908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_965ec174d9842908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_965ec174d9842908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_965ec174d9842908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_965ec174d9842908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_965ec174d9842908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_965ec174d9842908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_965ec174d9842908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_965ec174d9842908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_965ec174d9842908)]
    fn reference_965ec174d9842908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_965ec174d9842908"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea75593734d3ebab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EA75593734D3EBAB, GROUP_NAME, "count_pcre_s_s_ea75593734d3ebab")]
    #[bench::empty(args = (0usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea75593734d3ebab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea75593734d3ebab)]
    fn native_ea75593734d3ebab(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea75593734d3ebab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea75593734d3ebab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA75593734D3EBAB, GROUP_NAME, "count_rust_s_s_ea75593734d3ebab")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea75593734d3ebab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea75593734d3ebab)]
    fn rust_ea75593734d3ebab(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea75593734d3ebab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea75593734d3ebab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA75593734D3EBAB,
        GROUP_NAME,
        "count_rust_s_s_ea75593734d3ebab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea75593734d3ebab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea75593734d3ebab)]
    fn reference_ea75593734d3ebab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea75593734d3ebab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e68e3ec3578ff23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E68E3EC3578FF23B,
        GROUP_NAME,
        "count_pcre_d_autosave_revision_v_e68e3ec3578ff23b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e68e3ec3578ff23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e68e3ec3578ff23b)]
    fn native_e68e3ec3578ff23b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e68e3ec3578ff23b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e68e3ec3578ff23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E68E3EC3578FF23B,
        GROUP_NAME,
        "count_rust_d_autosave_revision_v_e68e3ec3578ff23b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e68e3ec3578ff23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e68e3ec3578ff23b)]
    fn rust_e68e3ec3578ff23b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e68e3ec3578ff23b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e68e3ec3578ff23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E68E3EC3578FF23B,
        GROUP_NAME,
        "count_rust_d_autosave_revision_v_e68e3ec3578ff23b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e68e3ec3578ff23b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e68e3ec3578ff23b)]
    fn reference_e68e3ec3578ff23b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e68e3ec3578ff23b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16b430688e7cbd44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16B430688E7CBD44,
        GROUP_NAME,
        "count_pcre_d_4_w_0_16b430688e7cbd44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::space_run(args = (8usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::alternating(args = (10usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16b430688e7cbd44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16b430688e7cbd44)]
    fn native_16b430688e7cbd44(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16b430688e7cbd44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16b430688e7cbd44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16B430688E7CBD44,
        GROUP_NAME,
        "count_rust_d_4_w_0_16b430688e7cbd44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16b430688e7cbd44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16b430688e7cbd44)]
    fn rust_16b430688e7cbd44(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16b430688e7cbd44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16b430688e7cbd44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16B430688E7CBD44,
        GROUP_NAME,
        "count_rust_d_4_w_0_16b430688e7cbd44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16b430688e7cbd44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16b430688e7cbd44)]
    fn reference_16b430688e7cbd44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16b430688e7cbd44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_680994b246404e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_680994B246404E33, GROUP_NAME, "count_pcre_br_680994b246404e33")]
    #[bench::empty(args = (0usize), setup = setup_native_680994b246404e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_680994b246404e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_680994b246404e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_680994b246404e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_680994b246404e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_680994b246404e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_680994b246404e33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_680994b246404e33)]
    #[bench::space_run(args = (8usize), setup = setup_native_680994b246404e33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_680994b246404e33)]
    #[bench::alternating(args = (10usize), setup = setup_native_680994b246404e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_680994b246404e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_680994b246404e33)]
    fn native_680994b246404e33(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_680994b246404e33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_680994b246404e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_680994B246404E33, GROUP_NAME, "count_rust_br_680994b246404e33")]
    #[bench::empty(args = (0usize), setup = setup_rust_680994b246404e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_680994b246404e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_680994b246404e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_680994b246404e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_680994b246404e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_680994b246404e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_680994b246404e33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_680994b246404e33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_680994b246404e33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_680994b246404e33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_680994b246404e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_680994b246404e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_680994b246404e33)]
    fn rust_680994b246404e33(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_680994b246404e33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_680994b246404e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_680994B246404E33,
        GROUP_NAME,
        "count_rust_br_680994b246404e33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_680994b246404e33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_680994b246404e33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_680994b246404e33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_680994b246404e33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_680994b246404e33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_680994b246404e33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_680994b246404e33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_680994b246404e33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_680994b246404e33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_680994b246404e33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_680994b246404e33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_680994b246404e33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_680994b246404e33)]
    fn reference_680994b246404e33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_680994b246404e33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_097af9be36ec985f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_097AF9BE36EC985F,
        GROUP_NAME,
        "count_pcre_t_facter_add_puppet_097af9be36ec985f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_097af9be36ec985f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_097af9be36ec985f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_097af9be36ec985f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_097af9be36ec985f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_097af9be36ec985f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_097af9be36ec985f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_097af9be36ec985f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_097af9be36ec985f)]
    #[bench::space_run(args = (8usize), setup = setup_native_097af9be36ec985f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_097af9be36ec985f)]
    #[bench::alternating(args = (10usize), setup = setup_native_097af9be36ec985f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_097af9be36ec985f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_097af9be36ec985f)]
    fn native_097af9be36ec985f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_097af9be36ec985f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_097af9be36ec985f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_097AF9BE36EC985F,
        GROUP_NAME,
        "count_rust_t_facter_add_puppet_097af9be36ec985f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_097af9be36ec985f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_097af9be36ec985f)]
    fn rust_097af9be36ec985f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_097af9be36ec985f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_097af9be36ec985f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_097AF9BE36EC985F,
        GROUP_NAME,
        "count_rust_t_facter_add_puppet_097af9be36ec985f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_097af9be36ec985f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_097af9be36ec985f)]
    fn reference_097af9be36ec985f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_097af9be36ec985f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d72e22d37a22dd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D72E22D37A22DD4E,
        GROUP_NAME,
        "count_pcre_t_puppet_parser_functions_d72e22d37a22dd4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d72e22d37a22dd4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d72e22d37a22dd4e)]
    fn native_d72e22d37a22dd4e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d72e22d37a22dd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d72e22d37a22dd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D72E22D37A22DD4E,
        GROUP_NAME,
        "count_rust_t_puppet_parser_functions_d72e22d37a22dd4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d72e22d37a22dd4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d72e22d37a22dd4e)]
    fn rust_d72e22d37a22dd4e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d72e22d37a22dd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d72e22d37a22dd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D72E22D37A22DD4E,
        GROUP_NAME,
        "count_rust_t_puppet_parser_functions_d72e22d37a22dd4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d72e22d37a22dd4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d72e22d37a22dd4e)]
    fn reference_d72e22d37a22dd4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d72e22d37a22dd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5941234f21069f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5941234F21069F6,
        GROUP_NAME,
        "count_pcre_s_3_3_b5941234f21069f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5941234f21069f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5941234f21069f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5941234f21069f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5941234f21069f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5941234f21069f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5941234f21069f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5941234f21069f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5941234f21069f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5941234f21069f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5941234f21069f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5941234f21069f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5941234f21069f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5941234f21069f6)]
    fn native_b5941234f21069f6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5941234f21069f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5941234f21069f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5941234F21069F6, GROUP_NAME, "count_rust_s_3_3_b5941234f21069f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5941234f21069f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5941234f21069f6)]
    fn rust_b5941234f21069f6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5941234f21069f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5941234f21069f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5941234F21069F6,
        GROUP_NAME,
        "count_rust_s_3_3_b5941234f21069f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5941234f21069f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5941234f21069f6)]
    fn reference_b5941234f21069f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5941234f21069f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0a12b5cfbabcc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0A12B5CFBABCC0E,
        GROUP_NAME,
        "count_pcre_s_deprecated_unsafe_console_a0a12b5cfbabcc0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0a12b5cfbabcc0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0a12b5cfbabcc0e)]
    fn native_a0a12b5cfbabcc0e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0a12b5cfbabcc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0a12b5cfbabcc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0A12B5CFBABCC0E,
        GROUP_NAME,
        "count_rust_s_deprecated_unsafe_console_a0a12b5cfbabcc0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0a12b5cfbabcc0e)]
    fn rust_a0a12b5cfbabcc0e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0a12b5cfbabcc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0a12b5cfbabcc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0A12B5CFBABCC0E,
        GROUP_NAME,
        "count_rust_s_deprecated_unsafe_console_a0a12b5cfbabcc0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0a12b5cfbabcc0e)]
    fn reference_a0a12b5cfbabcc0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0a12b5cfbabcc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8188cec3dc174e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8188CEC3DC174E83,
        GROUP_NAME,
        "count_pcre_i_s_drop_s_8188cec3dc174e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::space_run(args = (8usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::alternating(args = (10usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8188cec3dc174e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8188cec3dc174e83)]
    fn native_8188cec3dc174e83(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8188cec3dc174e83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8188cec3dc174e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8188CEC3DC174E83,
        GROUP_NAME,
        "count_rust_i_s_drop_s_8188cec3dc174e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8188cec3dc174e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8188cec3dc174e83)]
    fn rust_8188cec3dc174e83(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8188cec3dc174e83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8188cec3dc174e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8188CEC3DC174E83,
        GROUP_NAME,
        "count_rust_i_s_drop_s_8188cec3dc174e83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8188cec3dc174e83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8188cec3dc174e83)]
    fn reference_8188cec3dc174e83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8188cec3dc174e83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5398ed6f91a7022b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5398ED6F91A7022B,
        GROUP_NAME,
        "count_pcre_i_s_alter_s_5398ed6f91a7022b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5398ed6f91a7022b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5398ed6f91a7022b)]
    fn native_5398ed6f91a7022b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5398ed6f91a7022b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5398ed6f91a7022b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5398ED6F91A7022B,
        GROUP_NAME,
        "count_rust_i_s_alter_s_5398ed6f91a7022b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5398ed6f91a7022b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5398ed6f91a7022b)]
    fn rust_5398ed6f91a7022b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5398ed6f91a7022b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5398ed6f91a7022b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5398ED6F91A7022B,
        GROUP_NAME,
        "count_rust_i_s_alter_s_5398ed6f91a7022b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5398ed6f91a7022b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5398ed6f91a7022b)]
    fn reference_5398ed6f91a7022b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5398ed6f91a7022b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5fe77e0aefeb3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5FE77E0AEFEB3BE,
        GROUP_NAME,
        "count_pcre_s_a_z_a_f5fe77e0aefeb3be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5fe77e0aefeb3be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5fe77e0aefeb3be)]
    fn native_f5fe77e0aefeb3be(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5fe77e0aefeb3be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5fe77e0aefeb3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5FE77E0AEFEB3BE,
        GROUP_NAME,
        "count_rust_s_a_z_a_f5fe77e0aefeb3be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5fe77e0aefeb3be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5fe77e0aefeb3be)]
    fn rust_f5fe77e0aefeb3be(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5fe77e0aefeb3be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5fe77e0aefeb3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5FE77E0AEFEB3BE,
        GROUP_NAME,
        "count_rust_s_a_z_a_f5fe77e0aefeb3be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5fe77e0aefeb3be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5fe77e0aefeb3be)]
    fn reference_f5fe77e0aefeb3be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5fe77e0aefeb3be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d636b9225865f386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D636B9225865F386,
        GROUP_NAME,
        "count_pcre_s_ifn_def_endif_d636b9225865f386"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d636b9225865f386)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d636b9225865f386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d636b9225865f386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d636b9225865f386)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d636b9225865f386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d636b9225865f386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d636b9225865f386)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d636b9225865f386)]
    #[bench::space_run(args = (8usize), setup = setup_native_d636b9225865f386)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d636b9225865f386)]
    #[bench::alternating(args = (10usize), setup = setup_native_d636b9225865f386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d636b9225865f386)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d636b9225865f386)]
    fn native_d636b9225865f386(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d636b9225865f386"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d636b9225865f386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D636B9225865F386,
        GROUP_NAME,
        "count_rust_s_ifn_def_endif_d636b9225865f386"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d636b9225865f386)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d636b9225865f386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d636b9225865f386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d636b9225865f386)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d636b9225865f386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d636b9225865f386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d636b9225865f386)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d636b9225865f386)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d636b9225865f386)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d636b9225865f386)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d636b9225865f386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d636b9225865f386)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d636b9225865f386)]
    fn rust_d636b9225865f386(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d636b9225865f386"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d636b9225865f386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D636B9225865F386,
        GROUP_NAME,
        "count_rust_s_ifn_def_endif_d636b9225865f386"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d636b9225865f386)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d636b9225865f386)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d636b9225865f386)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d636b9225865f386)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d636b9225865f386)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d636b9225865f386)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d636b9225865f386)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d636b9225865f386)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d636b9225865f386)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d636b9225865f386)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d636b9225865f386)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d636b9225865f386)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d636b9225865f386)]
    fn reference_d636b9225865f386(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d636b9225865f386"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08eb63514a646a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08EB63514A646A5F,
        GROUP_NAME,
        "count_pcre_a_s_def_s_08eb63514a646a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08eb63514a646a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08eb63514a646a5f)]
    fn native_08eb63514a646a5f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08eb63514a646a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08eb63514a646a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08EB63514A646A5F,
        GROUP_NAME,
        "count_rust_a_s_def_s_08eb63514a646a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08eb63514a646a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08eb63514a646a5f)]
    fn rust_08eb63514a646a5f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08eb63514a646a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08eb63514a646a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08EB63514A646A5F,
        GROUP_NAME,
        "count_rust_a_s_def_s_08eb63514a646a5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08eb63514a646a5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08eb63514a646a5f)]
    fn reference_08eb63514a646a5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08eb63514a646a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8a41ab60ec498b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8A41AB60EC498B3,
        GROUP_NAME,
        "count_pcre_s_insert_s_b8a41ab60ec498b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8a41ab60ec498b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8a41ab60ec498b3)]
    fn native_b8a41ab60ec498b3(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8a41ab60ec498b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8a41ab60ec498b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8A41AB60EC498B3,
        GROUP_NAME,
        "count_rust_s_insert_s_b8a41ab60ec498b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8a41ab60ec498b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8a41ab60ec498b3)]
    fn rust_b8a41ab60ec498b3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8a41ab60ec498b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8a41ab60ec498b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8A41AB60EC498B3,
        GROUP_NAME,
        "count_rust_s_insert_s_b8a41ab60ec498b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8a41ab60ec498b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8a41ab60ec498b3)]
    fn reference_b8a41ab60ec498b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8a41ab60ec498b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62ecc0f0b20bdf03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62ECC0F0B20BDF03,
        GROUP_NAME,
        "count_pcre_s_insert_replace_s_62ecc0f0b20bdf03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::space_run(args = (8usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::alternating(args = (10usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62ecc0f0b20bdf03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62ecc0f0b20bdf03)]
    fn native_62ecc0f0b20bdf03(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62ecc0f0b20bdf03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62ecc0f0b20bdf03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62ECC0F0B20BDF03,
        GROUP_NAME,
        "count_rust_s_insert_replace_s_62ecc0f0b20bdf03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62ecc0f0b20bdf03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62ecc0f0b20bdf03)]
    fn rust_62ecc0f0b20bdf03(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62ecc0f0b20bdf03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62ecc0f0b20bdf03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62ECC0F0B20BDF03,
        GROUP_NAME,
        "count_rust_s_insert_replace_s_62ecc0f0b20bdf03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62ecc0f0b20bdf03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62ecc0f0b20bdf03)]
    fn reference_62ecc0f0b20bdf03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62ecc0f0b20bdf03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a50b31389dd7ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A50B31389DD7EE1,
        GROUP_NAME,
        "count_pcre_s_todo_fixme_s_7a50b31389dd7ee1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a50b31389dd7ee1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a50b31389dd7ee1)]
    fn native_7a50b31389dd7ee1(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a50b31389dd7ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a50b31389dd7ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A50B31389DD7EE1,
        GROUP_NAME,
        "count_rust_s_todo_fixme_s_7a50b31389dd7ee1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a50b31389dd7ee1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a50b31389dd7ee1)]
    fn rust_7a50b31389dd7ee1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a50b31389dd7ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a50b31389dd7ee1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A50B31389DD7EE1,
        GROUP_NAME,
        "count_rust_s_todo_fixme_s_7a50b31389dd7ee1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a50b31389dd7ee1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a50b31389dd7ee1)]
    fn reference_7a50b31389dd7ee1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a50b31389dd7ee1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a80b6abf26c7e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A80B6ABF26C7E61,
        GROUP_NAME,
        "count_pcre_s_classes_methods_lines_8a80b6abf26c7e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a80b6abf26c7e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a80b6abf26c7e61)]
    fn native_8a80b6abf26c7e61(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a80b6abf26c7e61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a80b6abf26c7e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A80B6ABF26C7E61,
        GROUP_NAME,
        "count_rust_s_classes_methods_lines_8a80b6abf26c7e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a80b6abf26c7e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a80b6abf26c7e61)]
    fn rust_8a80b6abf26c7e61(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a80b6abf26c7e61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a80b6abf26c7e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A80B6ABF26C7E61,
        GROUP_NAME,
        "count_rust_s_classes_methods_lines_8a80b6abf26c7e61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a80b6abf26c7e61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a80b6abf26c7e61)]
    fn reference_8a80b6abf26c7e61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a80b6abf26c7e61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7659a3eff68affd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7659A3EFF68AFFD3,
        GROUP_NAME,
        "count_pcre_s_insert_delete_update_7659a3eff68affd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7659a3eff68affd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7659a3eff68affd3)]
    fn native_7659a3eff68affd3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7659a3eff68affd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7659a3eff68affd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7659A3EFF68AFFD3,
        GROUP_NAME,
        "count_rust_s_insert_delete_update_7659a3eff68affd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7659a3eff68affd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7659a3eff68affd3)]
    fn rust_7659a3eff68affd3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7659a3eff68affd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7659a3eff68affd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7659A3EFF68AFFD3,
        GROUP_NAME,
        "count_rust_s_insert_delete_update_7659a3eff68affd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7659a3eff68affd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7659a3eff68affd3)]
    fn reference_7659a3eff68affd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7659a3eff68affd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee24774a61c24c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE24774A61C24C4D,
        GROUP_NAME,
        "count_pcre_s_create_alter_truncate_ee24774a61c24c4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee24774a61c24c4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee24774a61c24c4d)]
    fn native_ee24774a61c24c4d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee24774a61c24c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee24774a61c24c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE24774A61C24C4D,
        GROUP_NAME,
        "count_rust_s_create_alter_truncate_ee24774a61c24c4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee24774a61c24c4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee24774a61c24c4d)]
    fn rust_ee24774a61c24c4d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee24774a61c24c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee24774a61c24c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE24774A61C24C4D,
        GROUP_NAME,
        "count_rust_s_create_alter_truncate_ee24774a61c24c4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee24774a61c24c4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee24774a61c24c4d)]
    fn reference_ee24774a61c24c4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee24774a61c24c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db7b30d27b464248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB7B30D27B464248,
        GROUP_NAME,
        "count_rust_a_s_s_z_db7b30d27b464248"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db7b30d27b464248)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db7b30d27b464248)]
    fn rust_db7b30d27b464248(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db7b30d27b464248"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db7b30d27b464248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB7B30D27B464248,
        GROUP_NAME,
        "count_rust_a_s_s_z_db7b30d27b464248"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db7b30d27b464248)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db7b30d27b464248)]
    fn reference_db7b30d27b464248(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db7b30d27b464248"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85bfb2a7d12e369c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85BFB2A7D12E369C,
        GROUP_NAME,
        "count_rust_s_mod_base_config_85bfb2a7d12e369c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85bfb2a7d12e369c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85bfb2a7d12e369c)]
    fn rust_85bfb2a7d12e369c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85bfb2a7d12e369c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85bfb2a7d12e369c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85BFB2A7D12E369C,
        GROUP_NAME,
        "count_rust_s_mod_base_config_85bfb2a7d12e369c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85bfb2a7d12e369c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85bfb2a7d12e369c)]
    fn reference_85bfb2a7d12e369c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85bfb2a7d12e369c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5e75095e2156f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5E75095E2156F58,
        GROUP_NAME,
        "count_pcre_s_set_insert_update_d5e75095e2156f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5e75095e2156f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5e75095e2156f58)]
    fn native_d5e75095e2156f58(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5e75095e2156f58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5e75095e2156f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5E75095E2156F58,
        GROUP_NAME,
        "count_rust_s_set_insert_update_d5e75095e2156f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5e75095e2156f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5e75095e2156f58)]
    fn rust_d5e75095e2156f58(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5e75095e2156f58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5e75095e2156f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5E75095E2156F58,
        GROUP_NAME,
        "count_rust_s_set_insert_update_d5e75095e2156f58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5e75095e2156f58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5e75095e2156f58)]
    fn reference_d5e75095e2156f58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5e75095e2156f58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc2ddc7303ba380b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC2DDC7303BA380B,
        GROUP_NAME,
        "count_rust_s_s_select_show_bc2ddc7303ba380b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc2ddc7303ba380b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc2ddc7303ba380b)]
    fn rust_bc2ddc7303ba380b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc2ddc7303ba380b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc2ddc7303ba380b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC2DDC7303BA380B,
        GROUP_NAME,
        "count_rust_s_s_select_show_bc2ddc7303ba380b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc2ddc7303ba380b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc2ddc7303ba380b)]
    fn reference_bc2ddc7303ba380b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc2ddc7303ba380b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c22ae6a86d1cba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C22AE6A86D1CBA8,
        GROUP_NAME,
        "count_pcre_x20_x09_x21_x7e_6c22ae6a86d1cba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c22ae6a86d1cba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c22ae6a86d1cba8)]
    fn native_6c22ae6a86d1cba8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c22ae6a86d1cba8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c22ae6a86d1cba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C22AE6A86D1CBA8,
        GROUP_NAME,
        "count_rust_x20_x09_x21_x7e_6c22ae6a86d1cba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c22ae6a86d1cba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c22ae6a86d1cba8)]
    fn rust_6c22ae6a86d1cba8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c22ae6a86d1cba8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c22ae6a86d1cba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C22AE6A86D1CBA8,
        GROUP_NAME,
        "count_rust_x20_x09_x21_x7e_6c22ae6a86d1cba8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c22ae6a86d1cba8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c22ae6a86d1cba8)]
    fn reference_6c22ae6a86d1cba8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c22ae6a86d1cba8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e575b65ade0dadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E575B65ADE0DADB,
        GROUP_NAME,
        "count_pcre_s_cell_define_default_9e575b65ade0dadb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e575b65ade0dadb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e575b65ade0dadb)]
    fn native_9e575b65ade0dadb(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e575b65ade0dadb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e575b65ade0dadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E575B65ADE0DADB,
        GROUP_NAME,
        "count_rust_s_cell_define_default_9e575b65ade0dadb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e575b65ade0dadb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e575b65ade0dadb)]
    fn rust_9e575b65ade0dadb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e575b65ade0dadb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e575b65ade0dadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E575B65ADE0DADB,
        GROUP_NAME,
        "count_rust_s_cell_define_default_9e575b65ade0dadb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e575b65ade0dadb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e575b65ade0dadb)]
    fn reference_9e575b65ade0dadb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e575b65ade0dadb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87478f5c16601f0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87478F5C16601F0B,
        GROUP_NAME,
        "count_pcre_s_fastly_s_deliver_87478f5c16601f0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87478f5c16601f0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87478f5c16601f0b)]
    fn native_87478f5c16601f0b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87478f5c16601f0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87478f5c16601f0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87478F5C16601F0B,
        GROUP_NAME,
        "count_rust_s_fastly_s_deliver_87478f5c16601f0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87478f5c16601f0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87478f5c16601f0b)]
    fn rust_87478f5c16601f0b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87478f5c16601f0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87478f5c16601f0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87478F5C16601F0B,
        GROUP_NAME,
        "count_rust_s_fastly_s_deliver_87478f5c16601f0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87478f5c16601f0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87478f5c16601f0b)]
    fn reference_87478f5c16601f0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87478f5c16601f0b"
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
                criterion::BenchmarkId::new(NATIVE_5E5FF0C46F48566D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e5ff0c46f48566d(regime);
                    bencher.iter(|| native_5e5ff0c46f48566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E5FF0C46F48566D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e5ff0c46f48566d(regime);
                    bencher.iter(|| rust_5e5ff0c46f48566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E5FF0C46F48566D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e5ff0c46f48566d(regime);
                    bencher.iter(|| reference_5e5ff0c46f48566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FB29C0A56E28D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fb29c0a56e28d6d(regime);
                    bencher.iter(|| native_3fb29c0a56e28d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FB29C0A56E28D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fb29c0a56e28d6d(regime);
                    bencher.iter(|| rust_3fb29c0a56e28d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FB29C0A56E28D6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fb29c0a56e28d6d(regime);
                    bencher.iter(|| reference_3fb29c0a56e28d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A30CB05868008F48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a30cb05868008f48(regime);
                    bencher.iter(|| native_a30cb05868008f48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A30CB05868008F48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a30cb05868008f48(regime);
                    bencher.iter(|| rust_a30cb05868008f48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A30CB05868008F48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a30cb05868008f48(regime);
                    bencher.iter(|| reference_a30cb05868008f48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6A7EC3016F75421.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6a7ec3016f75421(regime);
                    bencher.iter(|| native_e6a7ec3016f75421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6A7EC3016F75421.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6a7ec3016f75421(regime);
                    bencher.iter(|| rust_e6a7ec3016f75421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6A7EC3016F75421.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6a7ec3016f75421(regime);
                    bencher.iter(|| reference_e6a7ec3016f75421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03FE2DA1BA6BF82F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03fe2da1ba6bf82f(regime);
                    bencher.iter(|| rust_03fe2da1ba6bf82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03FE2DA1BA6BF82F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03fe2da1ba6bf82f(regime);
                    bencher.iter(|| reference_03fe2da1ba6bf82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_965EC174D9842908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_965ec174d9842908(regime);
                    bencher.iter(|| native_965ec174d9842908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_965EC174D9842908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_965ec174d9842908(regime);
                    bencher.iter(|| rust_965ec174d9842908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_965EC174D9842908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_965ec174d9842908(regime);
                    bencher.iter(|| reference_965ec174d9842908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA75593734D3EBAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea75593734d3ebab(regime);
                    bencher.iter(|| native_ea75593734d3ebab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA75593734D3EBAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea75593734d3ebab(regime);
                    bencher.iter(|| rust_ea75593734d3ebab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA75593734D3EBAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea75593734d3ebab(regime);
                    bencher.iter(|| reference_ea75593734d3ebab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E68E3EC3578FF23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e68e3ec3578ff23b(regime);
                    bencher.iter(|| native_e68e3ec3578ff23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E68E3EC3578FF23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e68e3ec3578ff23b(regime);
                    bencher.iter(|| rust_e68e3ec3578ff23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E68E3EC3578FF23B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e68e3ec3578ff23b(regime);
                    bencher.iter(|| reference_e68e3ec3578ff23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16B430688E7CBD44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16b430688e7cbd44(regime);
                    bencher.iter(|| native_16b430688e7cbd44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16B430688E7CBD44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16b430688e7cbd44(regime);
                    bencher.iter(|| rust_16b430688e7cbd44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16B430688E7CBD44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16b430688e7cbd44(regime);
                    bencher.iter(|| reference_16b430688e7cbd44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_680994B246404E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_680994b246404e33(regime);
                    bencher.iter(|| native_680994b246404e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_680994B246404E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_680994b246404e33(regime);
                    bencher.iter(|| rust_680994b246404e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_680994B246404E33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_680994b246404e33(regime);
                    bencher.iter(|| reference_680994b246404e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_097AF9BE36EC985F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_097af9be36ec985f(regime);
                    bencher.iter(|| native_097af9be36ec985f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_097AF9BE36EC985F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_097af9be36ec985f(regime);
                    bencher.iter(|| rust_097af9be36ec985f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_097AF9BE36EC985F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_097af9be36ec985f(regime);
                    bencher.iter(|| reference_097af9be36ec985f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D72E22D37A22DD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d72e22d37a22dd4e(regime);
                    bencher.iter(|| native_d72e22d37a22dd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D72E22D37A22DD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d72e22d37a22dd4e(regime);
                    bencher.iter(|| rust_d72e22d37a22dd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D72E22D37A22DD4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d72e22d37a22dd4e(regime);
                    bencher.iter(|| reference_d72e22d37a22dd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5941234F21069F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5941234f21069f6(regime);
                    bencher.iter(|| native_b5941234f21069f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5941234F21069F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5941234f21069f6(regime);
                    bencher.iter(|| rust_b5941234f21069f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5941234F21069F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5941234f21069f6(regime);
                    bencher.iter(|| reference_b5941234f21069f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0A12B5CFBABCC0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0a12b5cfbabcc0e(regime);
                    bencher.iter(|| native_a0a12b5cfbabcc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0A12B5CFBABCC0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0a12b5cfbabcc0e(regime);
                    bencher.iter(|| rust_a0a12b5cfbabcc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0A12B5CFBABCC0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0a12b5cfbabcc0e(regime);
                    bencher.iter(|| reference_a0a12b5cfbabcc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8188CEC3DC174E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8188cec3dc174e83(regime);
                    bencher.iter(|| native_8188cec3dc174e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8188CEC3DC174E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8188cec3dc174e83(regime);
                    bencher.iter(|| rust_8188cec3dc174e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8188CEC3DC174E83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8188cec3dc174e83(regime);
                    bencher.iter(|| reference_8188cec3dc174e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5398ED6F91A7022B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5398ed6f91a7022b(regime);
                    bencher.iter(|| native_5398ed6f91a7022b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5398ED6F91A7022B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5398ed6f91a7022b(regime);
                    bencher.iter(|| rust_5398ed6f91a7022b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5398ED6F91A7022B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5398ed6f91a7022b(regime);
                    bencher.iter(|| reference_5398ed6f91a7022b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5FE77E0AEFEB3BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5fe77e0aefeb3be(regime);
                    bencher.iter(|| native_f5fe77e0aefeb3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5FE77E0AEFEB3BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5fe77e0aefeb3be(regime);
                    bencher.iter(|| rust_f5fe77e0aefeb3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5FE77E0AEFEB3BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5fe77e0aefeb3be(regime);
                    bencher.iter(|| reference_f5fe77e0aefeb3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D636B9225865F386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d636b9225865f386(regime);
                    bencher.iter(|| native_d636b9225865f386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D636B9225865F386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d636b9225865f386(regime);
                    bencher.iter(|| rust_d636b9225865f386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D636B9225865F386.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d636b9225865f386(regime);
                    bencher.iter(|| reference_d636b9225865f386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08EB63514A646A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08eb63514a646a5f(regime);
                    bencher.iter(|| native_08eb63514a646a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08EB63514A646A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08eb63514a646a5f(regime);
                    bencher.iter(|| rust_08eb63514a646a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08EB63514A646A5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08eb63514a646a5f(regime);
                    bencher.iter(|| reference_08eb63514a646a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8A41AB60EC498B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8a41ab60ec498b3(regime);
                    bencher.iter(|| native_b8a41ab60ec498b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8A41AB60EC498B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8a41ab60ec498b3(regime);
                    bencher.iter(|| rust_b8a41ab60ec498b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8A41AB60EC498B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8a41ab60ec498b3(regime);
                    bencher.iter(|| reference_b8a41ab60ec498b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62ECC0F0B20BDF03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62ecc0f0b20bdf03(regime);
                    bencher.iter(|| native_62ecc0f0b20bdf03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62ECC0F0B20BDF03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62ecc0f0b20bdf03(regime);
                    bencher.iter(|| rust_62ecc0f0b20bdf03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62ECC0F0B20BDF03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62ecc0f0b20bdf03(regime);
                    bencher.iter(|| reference_62ecc0f0b20bdf03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A50B31389DD7EE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a50b31389dd7ee1(regime);
                    bencher.iter(|| native_7a50b31389dd7ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A50B31389DD7EE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a50b31389dd7ee1(regime);
                    bencher.iter(|| rust_7a50b31389dd7ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A50B31389DD7EE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a50b31389dd7ee1(regime);
                    bencher.iter(|| reference_7a50b31389dd7ee1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A80B6ABF26C7E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a80b6abf26c7e61(regime);
                    bencher.iter(|| native_8a80b6abf26c7e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A80B6ABF26C7E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a80b6abf26c7e61(regime);
                    bencher.iter(|| rust_8a80b6abf26c7e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A80B6ABF26C7E61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a80b6abf26c7e61(regime);
                    bencher.iter(|| reference_8a80b6abf26c7e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7659A3EFF68AFFD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7659a3eff68affd3(regime);
                    bencher.iter(|| native_7659a3eff68affd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7659A3EFF68AFFD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7659a3eff68affd3(regime);
                    bencher.iter(|| rust_7659a3eff68affd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7659A3EFF68AFFD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7659a3eff68affd3(regime);
                    bencher.iter(|| reference_7659a3eff68affd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE24774A61C24C4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee24774a61c24c4d(regime);
                    bencher.iter(|| native_ee24774a61c24c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE24774A61C24C4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee24774a61c24c4d(regime);
                    bencher.iter(|| rust_ee24774a61c24c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE24774A61C24C4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee24774a61c24c4d(regime);
                    bencher.iter(|| reference_ee24774a61c24c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB7B30D27B464248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db7b30d27b464248(regime);
                    bencher.iter(|| rust_db7b30d27b464248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB7B30D27B464248.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db7b30d27b464248(regime);
                    bencher.iter(|| reference_db7b30d27b464248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85BFB2A7D12E369C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85bfb2a7d12e369c(regime);
                    bencher.iter(|| rust_85bfb2a7d12e369c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85BFB2A7D12E369C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85bfb2a7d12e369c(regime);
                    bencher.iter(|| reference_85bfb2a7d12e369c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5E75095E2156F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5e75095e2156f58(regime);
                    bencher.iter(|| native_d5e75095e2156f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5E75095E2156F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5e75095e2156f58(regime);
                    bencher.iter(|| rust_d5e75095e2156f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5E75095E2156F58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5e75095e2156f58(regime);
                    bencher.iter(|| reference_d5e75095e2156f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC2DDC7303BA380B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc2ddc7303ba380b(regime);
                    bencher.iter(|| rust_bc2ddc7303ba380b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC2DDC7303BA380B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc2ddc7303ba380b(regime);
                    bencher.iter(|| reference_bc2ddc7303ba380b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C22AE6A86D1CBA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c22ae6a86d1cba8(regime);
                    bencher.iter(|| native_6c22ae6a86d1cba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C22AE6A86D1CBA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c22ae6a86d1cba8(regime);
                    bencher.iter(|| rust_6c22ae6a86d1cba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C22AE6A86D1CBA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c22ae6a86d1cba8(regime);
                    bencher.iter(|| reference_6c22ae6a86d1cba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E575B65ADE0DADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e575b65ade0dadb(regime);
                    bencher.iter(|| native_9e575b65ade0dadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E575B65ADE0DADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e575b65ade0dadb(regime);
                    bencher.iter(|| rust_9e575b65ade0dadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E575B65ADE0DADB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e575b65ade0dadb(regime);
                    bencher.iter(|| reference_9e575b65ade0dadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87478F5C16601F0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87478f5c16601f0b(regime);
                    bencher.iter(|| native_87478f5c16601f0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87478F5C16601F0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87478f5c16601f0b(regime);
                    bencher.iter(|| rust_87478f5c16601f0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87478F5C16601F0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87478f5c16601f0b(regime);
                    bencher.iter(|| reference_87478f5c16601f0b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5E5FF0C46F48566D , RUST_5E5FF0C46F48566D , REFERENCE_5E5FF0C46F48566D , NATIVE_3FB29C0A56E28D6D , RUST_3FB29C0A56E28D6D , REFERENCE_3FB29C0A56E28D6D , NATIVE_A30CB05868008F48 , RUST_A30CB05868008F48 , REFERENCE_A30CB05868008F48 , NATIVE_E6A7EC3016F75421 , RUST_E6A7EC3016F75421 , REFERENCE_E6A7EC3016F75421 , RUST_03FE2DA1BA6BF82F , REFERENCE_03FE2DA1BA6BF82F , NATIVE_965EC174D9842908 , RUST_965EC174D9842908 , REFERENCE_965EC174D9842908 , NATIVE_EA75593734D3EBAB , RUST_EA75593734D3EBAB , REFERENCE_EA75593734D3EBAB , NATIVE_E68E3EC3578FF23B , RUST_E68E3EC3578FF23B , REFERENCE_E68E3EC3578FF23B , NATIVE_16B430688E7CBD44 , RUST_16B430688E7CBD44 , REFERENCE_16B430688E7CBD44 , NATIVE_680994B246404E33 , RUST_680994B246404E33 , REFERENCE_680994B246404E33 , NATIVE_097AF9BE36EC985F , RUST_097AF9BE36EC985F , REFERENCE_097AF9BE36EC985F , NATIVE_D72E22D37A22DD4E , RUST_D72E22D37A22DD4E , REFERENCE_D72E22D37A22DD4E , NATIVE_B5941234F21069F6 , RUST_B5941234F21069F6 , REFERENCE_B5941234F21069F6 , NATIVE_A0A12B5CFBABCC0E , RUST_A0A12B5CFBABCC0E , REFERENCE_A0A12B5CFBABCC0E , NATIVE_8188CEC3DC174E83 , RUST_8188CEC3DC174E83 , REFERENCE_8188CEC3DC174E83 , NATIVE_5398ED6F91A7022B , RUST_5398ED6F91A7022B , REFERENCE_5398ED6F91A7022B , NATIVE_F5FE77E0AEFEB3BE , RUST_F5FE77E0AEFEB3BE , REFERENCE_F5FE77E0AEFEB3BE , NATIVE_D636B9225865F386 , RUST_D636B9225865F386 , REFERENCE_D636B9225865F386 , NATIVE_08EB63514A646A5F , RUST_08EB63514A646A5F , REFERENCE_08EB63514A646A5F , NATIVE_B8A41AB60EC498B3 , RUST_B8A41AB60EC498B3 , REFERENCE_B8A41AB60EC498B3 , NATIVE_62ECC0F0B20BDF03 , RUST_62ECC0F0B20BDF03 , REFERENCE_62ECC0F0B20BDF03 , NATIVE_7A50B31389DD7EE1 , RUST_7A50B31389DD7EE1 , REFERENCE_7A50B31389DD7EE1 , NATIVE_8A80B6ABF26C7E61 , RUST_8A80B6ABF26C7E61 , REFERENCE_8A80B6ABF26C7E61 , NATIVE_7659A3EFF68AFFD3 , RUST_7659A3EFF68AFFD3 , REFERENCE_7659A3EFF68AFFD3 , NATIVE_EE24774A61C24C4D , RUST_EE24774A61C24C4D , REFERENCE_EE24774A61C24C4D , RUST_DB7B30D27B464248 , REFERENCE_DB7B30D27B464248 , RUST_85BFB2A7D12E369C , REFERENCE_85BFB2A7D12E369C , NATIVE_D5E75095E2156F58 , RUST_D5E75095E2156F58 , REFERENCE_D5E75095E2156F58 , RUST_BC2DDC7303BA380B , REFERENCE_BC2DDC7303BA380B , NATIVE_6C22AE6A86D1CBA8 , RUST_6C22AE6A86D1CBA8 , REFERENCE_6C22AE6A86D1CBA8 , NATIVE_9E575B65ADE0DADB , RUST_9E575B65ADE0DADB , REFERENCE_9E575B65ADE0DADB , NATIVE_87478F5C16601F0B , RUST_87478F5C16601F0B , REFERENCE_87478F5C16601F0B] , } , } ,);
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
