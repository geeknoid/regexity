//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_007";
regexity::regex!(
    Native0,
    "\\b(accept\\.charset_lookup|accept\\.encoding_lookup|accept\\.language_filter_basic|accept\\.language_lookup|accept\\.media_lookup)\\b",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\b(accept\\.charset_lookup|accept\\.encoding_lookup|accept\\.language_filter_basic|accept\\.language_lookup|accept\\.media_lookup)\\b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\b(f16|f32|f64|f128|comptime_float)\\b",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\b(f16|f32|f64|f128|comptime_float)\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\b(math\\.is_finite|math\\.is_infinite|math\\.is_nan|math\\.is_normal|math\\.is_subnormal)\\b",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\b(math\\.is_finite|math\\.is_infinite|math\\.is_nan|math\\.is_normal|math\\.is_subnormal)\\b",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\b(phys|raw|raw64|rx|txrq)\\b", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\b(phys|raw|raw64|rx|txrq)\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\b(no|yes|User|Off|Auto|Default)\\b",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\b(no|yes|User|Off|Auto|Default)\\b",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(bool|void|noreturn|type|anyerror|anytype)\\b",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b(bool|void|noreturn|type|anyerror|anytype)\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(if|else|while|for|return|foreach)\\b",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(if|else|while|for|return|foreach)\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\b(UPDATE|DELETE|INSERT|REPLACE|DROP|TRUNCATE)\\b",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\b(UPDATE|DELETE|INSERT|REPLACE|DROP|TRUNCATE)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(math\\.ceil|math\\.floor|math\\.roundeven|math\\.roundhalfdown|math\\.roundhalfup|math\\.round|math\\.trunc)\\b",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\b(math\\.ceil|math\\.floor|math\\.roundeven|math\\.roundhalfdown|math\\.roundhalfup|math\\.round|math\\.trunc)\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(void|auto|const|property|final|override|mixin|local)\\b",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(void|auto|const|property|final|override|mixin|local)\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\b(always|and|assign|attribute|begin|buf|bufif0|bufif1|case(xz)?|cmos|deassign|default|defparam|disable|edge|else|end(attribute|case|function|generate|module|primitive|specify|table|task)?|event|for|force|forever|fork|function|generate|genvar|highz(01)|if(none)?|initial|inout|input|integer|join|localparam|medium|module|large|macromodule|nand|negedge|nmos|nor|not|notif(01)|or|output|parameter|pmos|posedge|primitive|pull0|pull1|pulldown|pullup|rcmos|real|realtime|reg|release|repeat|rnmos|rpmos|rtran|rtranif(01)|scalared|signed|small|specify|specparam|strength|strong0|strong1|supply0|supply1|table|task|time|tran|tranif(01)|tri(01)?|tri(and|or|reg)|unsigned|vectored|wait|wand|weak(01)|while|wire|wor|xnor|xor)\\b",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\b(always|and|assign|attribute|begin|buf|bufif0|bufif1|case(xz)?|cmos|deassign|default|defparam|disable|edge|else|end(attribute|case|function|generate|module|primitive|specify|table|task)?|event|for|force|forever|fork|function|generate|genvar|highz(01)|if(none)?|initial|inout|input|integer|join|localparam|medium|module|large|macromodule|nand|negedge|nmos|nor|not|notif(01)|or|output|parameter|pmos|posedge|primitive|pull0|pull1|pulldown|pullup|rcmos|real|realtime|reg|release|repeat|rnmos|rpmos|rtran|rtranif(01)|scalared|signed|small|specify|specparam|strength|strong0|strong1|supply0|supply1|table|task|time|tran|tranif(01)|tri(01)?|tri(and|or|reg)|unsigned|vectored|wait|wand|weak(01)|while|wire|wor|xnor|xor)\\b",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(artifact|artifact_stageless|drow_listener_smb|drow_proxyserver|listener_create|powershell|powershell_encode_oneliner|powershell_encode_stager|shellcode)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b(artifact|artifact_stageless|drow_listener_smb|drow_proxyserver|listener_create|powershell|powershell_encode_oneliner|powershell_encode_stager|shellcode)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(parse_time_delta|std\\.integer2time|std\\.time|strftime|time\\.add|time\\.hex_to_time|time\\.is_after|time\\.runits|time\\.sub|time\\.units)\\b",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\b(parse_time_delta|std\\.integer2time|std\\.time|strftime|time\\.add|time\\.hex_to_time|time\\.is_after|time\\.runits|time\\.sub|time\\.units)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\b(c_short|c_ushort|c_int|c_uint|c_long|c_ulong|c_longlong|c_ulonglong|c_longdouble|c_void)\\b",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\b(c_short|c_ushort|c_int|c_uint|c_long|c_ulong|c_longlong|c_ulonglong|c_longdouble|c_void)\\b",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(for|if|return|continue|break|default|else|while|case|switch|fallthrough)\\b",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b(for|if|return|continue|break|default|else|while|case|switch|fallthrough)\\b",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(break|case|continue|default|do|else|for|if|return|switch|while)\\b",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b(break|case|continue|default|do|else|for|if|return|switch|while)\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(addr\\.extract_bits|addr\\.is_ipv4|addr\\.is_ipv6|fastly\\.hash|fastly\\.try_select_shield|http_status_matches|resp\\.tarpit|setcookie\\.delete_by_name|setcookie\\.get_value_by_name|std\\.collect|std\\.count|std\\.strcasecmp|subfield)\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(addr\\.extract_bits|addr\\.is_ipv4|addr\\.is_ipv6|fastly\\.hash|fastly\\.try_select_shield|http_status_matches|resp\\.tarpit|setcookie\\.delete_by_name|setcookie\\.get_value_by_name|std\\.collect|std\\.count|std\\.strcasecmp|subfield)\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\b(math\\.acosh|math\\.acos|math\\.asinh|math\\.asin|math\\.atan2|math\\.atanh|math\\.atan|math\\.cosh|math\\.cos|math\\.sinh|math\\.sin|math\\.sqrt|math\\.tanh|math\\.tan)\\b",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\b(math\\.acosh|math\\.acos|math\\.asinh|math\\.asin|math\\.atan2|math\\.atanh|math\\.atan|math\\.cosh|math\\.cos|math\\.sinh|math\\.sin|math\\.sqrt|math\\.tanh|math\\.tan)\\b",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\b(chdir|createNewFile|cwd|deleteFile|getFileName|getFileParent|getFileProper|lastModified|listRoots|lof|ls|mkdir|rename|setLastModified|setReadOnly)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\b(chdir|createNewFile|cwd|deleteFile|getFileName|getFileParent|getFileProper|lastModified|listRoots|lof|ls|mkdir|rename|setLastModified|setReadOnly)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\b(int|uint|float|double|bool|int32|int64|int16|int8|uint32|uint64|uint16|uint8|float32|float64)\\b",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\b(int|uint|float|double|bool|int32|int64|int16|int8|uint32|uint64|uint16|uint8|float32|float64)\\b",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\b(delay|DebuggerManager|elapsedTime|PluginManager|printidentity|require|settings|spawn|stats|tick|time|typeof|UserSettings|version|wait|warn)\\b",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\b(delay|DebuggerManager|elapsedTime|PluginManager|printidentity|require|settings|spawn|stats|tick|time|typeof|UserSettings|version|wait|warn)\\b",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\b(try|catch|finally|throw|throws|return|break|continue|do|for|while|switch|case|if|else|goto|synchronize|assert)\\b",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\b(try|catch|finally|throw|throws|return|break|continue|do|for|while|switch|case|if|else|goto|synchronize|assert)\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\b(open|type|val|let|rec|in|out|on|as|of|where|der|next|init|default|period|local|emit)\\b",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\b(open|type|val|let|rec|in|out|on|as|of|where|der|next|init|default|period|local|emit)\\b",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\b(before|and|reset|every|present|do|done|forall|initialize|match|with|end|automaton|then|continue|until|unless|if|else)\\b",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\b(before|and|reset|every|present|do|done|forall|initialize|match|with|end|automaton|then|continue|until|unless|if|else)\\b",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\b(__add|__call|__concat|__div|__idiv|__eq|__index|__le|__len|__lt|__metatable|__mod|__mode|__mul|__newindex|__pow|__sub|__tostring|__unm|__iter|__len|__type)\\b",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\b(__add|__call|__concat|__div|__idiv|__eq|__index|__le|__len|__lt|__metatable|__mod|__mode|__mul|__newindex|__pow|__sub|__tostring|__unm|__iter|__len|__type)\\b",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\b(point3d|point3f|point3h|normal3d|normal3f|normal3h|vector3d|vector3f|vector3h|color3d|color3f|color3h|color4d|color4f|color4h|frame4d|texCoord2h|texCoord2d|texCoord2f|texCoord3h|texCoord3d|texCoord3f)\\b",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\b(point3d|point3f|point3h|normal3d|normal3f|normal3h|vector3d|vector3f|vector3h|color3d|color3f|color3h|color4d|color4f|color4h|frame4d|texCoord2h|texCoord2d|texCoord2f|texCoord3h|texCoord3d|texCoord3f)\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\b(add|addAll|cast|clear|concat|copy|filter|flatten|map|pop|push|putAll|reduce|remove|removeAll|removeAt|retainAll|reverse|search|shift|size|sort|sorta|sortd|sortn|splice|sublist|sum)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\b(add|addAll|cast|clear|concat|copy|filter|flatten|map|pop|push|putAll|reduce|remove|removeAll|removeAt|retainAll|reverse|search|shift|size|sort|sorta|sortd|sortn|splice|sublist|sum)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\b(bool|uchar|int|uint|int64|uint64|half|float|double|string|token|asset|matrix2d|matrix3d|matrix4d|quatd|quatf|quath|double2|float2|half2|int2|double3|float3|half3|int3|double4|float4|half4|int4|rel)\\b",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\b(bool|uchar|int|uint|int64|uint64|half|float|double|string|token|asset|matrix2d|matrix3d|matrix4d|quatd|quatf|quath|double2|float2|half2|int2|double3|float3|half3|int3|double4|float4|half4|int4|rel)\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\b(attributes|config|connect|customData|default|dictionary|displayUnit|doc|inherits|kind|mapper|nameChildren|None|offset|payload|permission|prefixSubstitutions|properties|references|relocates|reorder|rootPrims|scale|subLayers|suffixSubstitutions|specializes|symmetryArguments|symmetryFunction|timeSamples|variants|variantSets)\\b",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\b(attributes|config|connect|customData|default|dictionary|displayUnit|doc|inherits|kind|mapper|nameChildren|None|offset|payload|permission|prefixSubstitutions|properties|references|relocates|reorder|rootPrims|scale|subLayers|suffixSubstitutions|specializes|symmetryArguments|symmetryFunction|timeSamples|variants|variantSets)\\b",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\b(bin\\.base64_to_hex|bin\\.hex_to_base64|crypto\\.decrypt_base64|crypto\\.decrypt_hex|crypto\\.encrypt_base64|crypto\\.encrypt_hex|digest\\.awsv4_hmac|digest\\.base64_decode|digest\\.base64|digest\\.base64url_decode|digest\\.base64url_nopad|digest\\.base64url_nopad_decode|digest\\.base64url|digest\\.ecdsa_verify|digest\\.hash_crc32|digest\\.hash_crc32b|digest\\.hash_md5|digest\\.hash_sha1_from_base64|digest\\.hash_sha1|digest\\.hash_sha224|digest\\.hash_sha256_from_base64|digest\\.hash_sha256|digest\\.hash_sha384|digest\\.hash_sha512_from_base64|digest\\.hash_sha512|digest\\.hmac_md5_base64|digest\\.hmac_md5|digest\\.hmac_sha1_base64|digest\\.hmac_sha1|digest\\.hmac_sha256_base64|digest\\.hmac_sha256|digest\\.hmac_sha512_base64|digest\\.hmac_sha512|digest\\.rsa_verify|digest\\.secure_is_equal|digest\\.time_hmac_md5|digest\\.time_hmac_sha1|digest\\.time_hmac_sha256|digest\\.time_hmac_sha512)\\b",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\b(bin\\.base64_to_hex|bin\\.hex_to_base64|crypto\\.decrypt_base64|crypto\\.decrypt_hex|crypto\\.encrypt_base64|crypto\\.encrypt_hex|digest\\.awsv4_hmac|digest\\.base64_decode|digest\\.base64|digest\\.base64url_decode|digest\\.base64url_nopad|digest\\.base64url_nopad_decode|digest\\.base64url|digest\\.ecdsa_verify|digest\\.hash_crc32|digest\\.hash_crc32b|digest\\.hash_md5|digest\\.hash_sha1_from_base64|digest\\.hash_sha1|digest\\.hash_sha224|digest\\.hash_sha256_from_base64|digest\\.hash_sha256|digest\\.hash_sha384|digest\\.hash_sha512_from_base64|digest\\.hash_sha512|digest\\.hmac_md5_base64|digest\\.hmac_md5|digest\\.hmac_sha1_base64|digest\\.hmac_sha1|digest\\.hmac_sha256_base64|digest\\.hmac_sha256|digest\\.hmac_sha512_base64|digest\\.hmac_sha512|digest\\.rsa_verify|digest\\.secure_is_equal|digest\\.time_hmac_md5|digest\\.time_hmac_sha1|digest\\.time_hmac_sha256|digest\\.time_hmac_sha512)\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\bstd(in|out|err)\\b", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\bstd(in|out|err)\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\b(DEBUG|Debug)\\b|(?i)\\b(debug)\\:",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\b(DEBUG|Debug)\\b|(?i)\\b(debug)\\:",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7666usize,
        id: "e043bde24bd32ed9",
        pattern: "\\b(accept\\.charset_lookup|accept\\.encoding_lookup|accept\\.language_filter_basic|accept\\.language_lookup|accept\\.media_lookup)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7697usize,
        id: "ea063dae22e35a60",
        pattern: "\\b(f16|f32|f64|f128|comptime_float)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
        index: 7719usize,
        id: "ee554e81399fadef",
        pattern: "\\b(math\\.is_finite|math\\.is_infinite|math\\.is_nan|math\\.is_normal|math\\.is_subnormal)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7733usize,
        id: "f6e274277a420da5",
        pattern: "\\b(phys|raw|raw64|rx|txrq)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
        index: 7726usize,
        id: "0edb98ce6da72f6a",
        pattern: "\\b(no|yes|User|Off|Auto|Default)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 7681usize,
        id: "5c3bcef2b0b65eb9",
        pattern: "\\b(bool|void|noreturn|type|anyerror|anytype)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
        index: 7706usize,
        id: "dce4e1ac100c9534",
        pattern: "\\b(if|else|while|for|return|foreach)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
        index: 7646usize,
        id: "ed5ce9fde20a006e",
        pattern: "\\b(UPDATE|DELETE|INSERT|REPLACE|DROP|TRUNCATE)\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/NoUpdatesInExecuteQueryRule.php",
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
        index: 7717usize,
        id: "67b9a5561ed0d8d6",
        pattern: "\\b(math\\.ceil|math\\.floor|math\\.roundeven|math\\.roundhalfdown|math\\.roundhalfup|math\\.round|math\\.trunc)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7750usize,
        id: "3db31cc698ef7821",
        pattern: "\\b(void|auto|const|property|final|override|mixin|local)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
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
        index: 7670usize,
        id: "09db32a5b70948d3",
        pattern: "\\b(always|and|assign|attribute|begin|buf|bufif0|bufif1|case(xz)?|cmos|deassign|default|defparam|disable|edge|else|end(attribute|case|function|generate|module|primitive|specify|table|task)?|event|for|force|forever|fork|function|generate|genvar|highz(01)|if(none)?|initial|inout|input|integer|join|localparam|medium|module|large|macromodule|nand|negedge|nmos|nor|not|notif(01)|or|output|parameter|pmos|posedge|primitive|pull0|pull1|pulldown|pullup|rcmos|real|realtime|reg|release|repeat|rnmos|rpmos|rtran|rtranif(01)|scalared|signed|small|specify|specparam|strength|strong0|strong1|supply0|supply1|table|task|time|tran|tranif(01)|tri(01)?|tri(and|or|reg)|unsigned|vectored|wait|wand|weak(01)|while|wire|wor|xnor|xor)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 7674usize,
        id: "7a7547006e7fa32f",
        pattern: "\\b(artifact|artifact_stageless|drow_listener_smb|drow_proxyserver|listener_create|powershell|powershell_encode_oneliner|powershell_encode_stager|shellcode)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
        index: 7730usize,
        id: "b682498047715397",
        pattern: "\\b(parse_time_delta|std\\.integer2time|std\\.time|strftime|time\\.add|time\\.hex_to_time|time\\.is_after|time\\.runits|time\\.sub|time\\.units)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7683usize,
        id: "fada2a5ce6893b2f",
        pattern: "\\b(c_short|c_ushort|c_int|c_uint|c_long|c_ulong|c_longlong|c_ulonglong|c_longdouble|c_void)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
        index: 7701usize,
        id: "ca43de5b481faf5d",
        pattern: "\\b(for|if|return|continue|break|default|else|while|case|switch|fallthrough)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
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
        index: 7682usize,
        id: "d72c7dfc82aa42c4",
        pattern: "\\b(break|case|continue|default|do|else|for|if|return|switch|while)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
        index: 7667usize,
        id: "098fc7716ccbaf64",
        pattern: "\\b(addr\\.extract_bits|addr\\.is_ipv4|addr\\.is_ipv6|fastly\\.hash|fastly\\.try_select_shield|http_status_matches|resp\\.tarpit|setcookie\\.delete_by_name|setcookie\\.get_value_by_name|std\\.collect|std\\.count|std\\.strcasecmp|subfield)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7716usize,
        id: "2dffd82ea0585574",
        pattern: "\\b(math\\.acosh|math\\.acos|math\\.asinh|math\\.asin|math\\.atan2|math\\.atanh|math\\.atan|math\\.cosh|math\\.cos|math\\.sinh|math\\.sin|math\\.sqrt|math\\.tanh|math\\.tan)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7684usize,
        id: "34f4d7d247b532e2",
        pattern: "\\b(chdir|createNewFile|cwd|deleteFile|getFileName|getFileParent|getFileProper|lastModified|listRoots|lof|ls|mkdir|rename|setLastModified|setReadOnly)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
        index: 7709usize,
        id: "520334e22a8f521d",
        pattern: "\\b(int|uint|float|double|bool|int32|int64|int16|int8|uint32|uint64|uint16|uint8|float32|float64)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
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
        index: 7689usize,
        id: "82a29a6ee6aad50d",
        pattern: "\\b(delay|DebuggerManager|elapsedTime|PluginManager|printidentity|require|settings|spawn|stats|tick|time|typeof|UserSettings|version|wait|warn)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7746usize,
        id: "7a5435b86cb8bb0a",
        pattern: "\\b(try|catch|finally|throw|throws|return|break|continue|do|for|while|switch|case|if|else|goto|synchronize|assert)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 7727usize,
        id: "eaba4c083543c064",
        pattern: "\\b(open|type|val|let|rec|in|out|on|as|of|where|der|next|init|default|period|local|emit)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7678usize,
        id: "84abae78c52601e6",
        pattern: "\\b(before|and|reset|every|present|do|done|forall|initialize|match|with|end|automaton|then|continue|until|unless|if|else)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7664usize,
        id: "0e694fe00a310acb",
        pattern: "\\b(__add|__call|__concat|__div|__idiv|__eq|__index|__le|__len|__lt|__metatable|__mod|__mode|__mul|__newindex|__pow|__sub|__tostring|__unm|__iter|__len|__type)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7734usize,
        id: "2fda237404399ace",
        pattern: "\\b(point3d|point3f|point3h|normal3d|normal3f|normal3h|vector3d|vector3f|vector3h|color3d|color3f|color3h|color4d|color4f|color4h|frame4d|texCoord2h|texCoord2d|texCoord2f|texCoord3h|texCoord3d|texCoord3f)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 7668usize,
        id: "ee6bdfb0a6320bf4",
        pattern: "\\b(add|addAll|cast|clear|concat|copy|filter|flatten|map|pop|push|putAll|reduce|remove|removeAll|removeAt|retainAll|reverse|search|shift|size|sort|sorta|sortd|sortn|splice|sublist|sum)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
        index: 7680usize,
        id: "68a8bff940942dac",
        pattern: "\\b(bool|uchar|int|uint|int64|uint64|half|float|double|string|token|asset|matrix2d|matrix3d|matrix4d|quatd|quatf|quath|double2|float2|half2|int2|double3|float3|half3|int3|double4|float4|half4|int4|rel)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 7676usize,
        id: "6a2e224fac79e90a",
        pattern: "\\b(attributes|config|connect|customData|default|dictionary|displayUnit|doc|inherits|kind|mapper|nameChildren|None|offset|payload|permission|prefixSubstitutions|properties|references|relocates|reorder|rootPrims|scale|subLayers|suffixSubstitutions|specializes|symmetryArguments|symmetryFunction|timeSamples|variants|variantSets)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 7679usize,
        id: "b3eccf99ee787ac0",
        pattern: "\\b(bin\\.base64_to_hex|bin\\.hex_to_base64|crypto\\.decrypt_base64|crypto\\.decrypt_hex|crypto\\.encrypt_base64|crypto\\.encrypt_hex|digest\\.awsv4_hmac|digest\\.base64_decode|digest\\.base64|digest\\.base64url_decode|digest\\.base64url_nopad|digest\\.base64url_nopad_decode|digest\\.base64url|digest\\.ecdsa_verify|digest\\.hash_crc32|digest\\.hash_crc32b|digest\\.hash_md5|digest\\.hash_sha1_from_base64|digest\\.hash_sha1|digest\\.hash_sha224|digest\\.hash_sha256_from_base64|digest\\.hash_sha256|digest\\.hash_sha384|digest\\.hash_sha512_from_base64|digest\\.hash_sha512|digest\\.hmac_md5_base64|digest\\.hmac_md5|digest\\.hmac_sha1_base64|digest\\.hmac_sha1|digest\\.hmac_sha256_base64|digest\\.hmac_sha256|digest\\.hmac_sha512_base64|digest\\.hmac_sha512|digest\\.rsa_verify|digest\\.secure_is_equal|digest\\.time_hmac_md5|digest\\.time_hmac_sha1|digest\\.time_hmac_sha256|digest\\.time_hmac_sha512)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7987usize,
        id: "56e87c8451d65911",
        pattern: "\\bstd(in|out|err)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 7629usize,
        id: "1617a2cf2f2edb2b",
        pattern: "\\b(DEBUG|Debug)\\b|(?i)\\b(debug)\\:",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
    fn setup_native_e043bde24bd32ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E043BDE24BD32ED9,
        GROUP_NAME,
        "count_pcre_b_accept_charset_lookup_e043bde24bd32ed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e043bde24bd32ed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e043bde24bd32ed9)]
    fn native_e043bde24bd32ed9(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e043bde24bd32ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e043bde24bd32ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E043BDE24BD32ED9,
        GROUP_NAME,
        "count_rust_b_accept_charset_lookup_e043bde24bd32ed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e043bde24bd32ed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e043bde24bd32ed9)]
    fn rust_e043bde24bd32ed9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e043bde24bd32ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e043bde24bd32ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E043BDE24BD32ED9,
        GROUP_NAME,
        "count_rust_b_accept_charset_lookup_e043bde24bd32ed9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e043bde24bd32ed9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e043bde24bd32ed9)]
    fn reference_e043bde24bd32ed9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e043bde24bd32ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea063dae22e35a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA063DAE22E35A60,
        GROUP_NAME,
        "count_pcre_b_f16_f32_f64_ea063dae22e35a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea063dae22e35a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea063dae22e35a60)]
    fn native_ea063dae22e35a60(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea063dae22e35a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea063dae22e35a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA063DAE22E35A60,
        GROUP_NAME,
        "count_rust_b_f16_f32_f64_ea063dae22e35a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea063dae22e35a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea063dae22e35a60)]
    fn rust_ea063dae22e35a60(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea063dae22e35a60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea063dae22e35a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA063DAE22E35A60,
        GROUP_NAME,
        "count_rust_b_f16_f32_f64_ea063dae22e35a60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea063dae22e35a60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea063dae22e35a60)]
    fn reference_ea063dae22e35a60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea063dae22e35a60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee554e81399fadef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE554E81399FADEF,
        GROUP_NAME,
        "count_pcre_b_math_is_finite_ee554e81399fadef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee554e81399fadef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee554e81399fadef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee554e81399fadef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee554e81399fadef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee554e81399fadef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee554e81399fadef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee554e81399fadef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee554e81399fadef)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee554e81399fadef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee554e81399fadef)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee554e81399fadef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee554e81399fadef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee554e81399fadef)]
    fn native_ee554e81399fadef(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee554e81399fadef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee554e81399fadef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE554E81399FADEF,
        GROUP_NAME,
        "count_rust_b_math_is_finite_ee554e81399fadef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee554e81399fadef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee554e81399fadef)]
    fn rust_ee554e81399fadef(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee554e81399fadef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee554e81399fadef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE554E81399FADEF,
        GROUP_NAME,
        "count_rust_b_math_is_finite_ee554e81399fadef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee554e81399fadef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee554e81399fadef)]
    fn reference_ee554e81399fadef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee554e81399fadef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6e274277a420da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6E274277A420DA5,
        GROUP_NAME,
        "count_pcre_b_phys_raw_raw64_f6e274277a420da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6e274277a420da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6e274277a420da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6e274277a420da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6e274277a420da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6e274277a420da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6e274277a420da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6e274277a420da5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6e274277a420da5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6e274277a420da5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6e274277a420da5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6e274277a420da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6e274277a420da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6e274277a420da5)]
    fn native_f6e274277a420da5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6e274277a420da5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6e274277a420da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6E274277A420DA5,
        GROUP_NAME,
        "count_rust_b_phys_raw_raw64_f6e274277a420da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6e274277a420da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6e274277a420da5)]
    fn rust_f6e274277a420da5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6e274277a420da5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6e274277a420da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6E274277A420DA5,
        GROUP_NAME,
        "count_rust_b_phys_raw_raw64_f6e274277a420da5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6e274277a420da5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6e274277a420da5)]
    fn reference_f6e274277a420da5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6e274277a420da5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0edb98ce6da72f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EDB98CE6DA72F6A,
        GROUP_NAME,
        "count_pcre_b_no_yes_user_0edb98ce6da72f6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0edb98ce6da72f6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0edb98ce6da72f6a)]
    fn native_0edb98ce6da72f6a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0edb98ce6da72f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0edb98ce6da72f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EDB98CE6DA72F6A,
        GROUP_NAME,
        "count_rust_b_no_yes_user_0edb98ce6da72f6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0edb98ce6da72f6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0edb98ce6da72f6a)]
    fn rust_0edb98ce6da72f6a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0edb98ce6da72f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0edb98ce6da72f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EDB98CE6DA72F6A,
        GROUP_NAME,
        "count_rust_b_no_yes_user_0edb98ce6da72f6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0edb98ce6da72f6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0edb98ce6da72f6a)]
    fn reference_0edb98ce6da72f6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0edb98ce6da72f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c3bcef2b0b65eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C3BCEF2B0B65EB9,
        GROUP_NAME,
        "count_pcre_b_bool_void_noreturn_5c3bcef2b0b65eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c3bcef2b0b65eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c3bcef2b0b65eb9)]
    fn native_5c3bcef2b0b65eb9(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c3bcef2b0b65eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c3bcef2b0b65eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C3BCEF2B0B65EB9,
        GROUP_NAME,
        "count_rust_b_bool_void_noreturn_5c3bcef2b0b65eb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c3bcef2b0b65eb9)]
    fn rust_5c3bcef2b0b65eb9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c3bcef2b0b65eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c3bcef2b0b65eb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C3BCEF2B0B65EB9,
        GROUP_NAME,
        "count_rust_b_bool_void_noreturn_5c3bcef2b0b65eb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c3bcef2b0b65eb9)]
    fn reference_5c3bcef2b0b65eb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c3bcef2b0b65eb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dce4e1ac100c9534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCE4E1AC100C9534,
        GROUP_NAME,
        "count_pcre_b_if_else_while_dce4e1ac100c9534"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::space_run(args = (8usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::alternating(args = (10usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dce4e1ac100c9534)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dce4e1ac100c9534)]
    fn native_dce4e1ac100c9534(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dce4e1ac100c9534"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dce4e1ac100c9534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCE4E1AC100C9534,
        GROUP_NAME,
        "count_rust_b_if_else_while_dce4e1ac100c9534"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dce4e1ac100c9534)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dce4e1ac100c9534)]
    fn rust_dce4e1ac100c9534(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dce4e1ac100c9534"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dce4e1ac100c9534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCE4E1AC100C9534,
        GROUP_NAME,
        "count_rust_b_if_else_while_dce4e1ac100c9534"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dce4e1ac100c9534)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dce4e1ac100c9534)]
    fn reference_dce4e1ac100c9534(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dce4e1ac100c9534"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed5ce9fde20a006e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED5CE9FDE20A006E,
        GROUP_NAME,
        "count_pcre_b_update_delete_insert_ed5ce9fde20a006e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed5ce9fde20a006e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed5ce9fde20a006e)]
    fn native_ed5ce9fde20a006e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed5ce9fde20a006e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed5ce9fde20a006e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED5CE9FDE20A006E,
        GROUP_NAME,
        "count_rust_b_update_delete_insert_ed5ce9fde20a006e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed5ce9fde20a006e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed5ce9fde20a006e)]
    fn rust_ed5ce9fde20a006e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed5ce9fde20a006e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed5ce9fde20a006e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED5CE9FDE20A006E,
        GROUP_NAME,
        "count_rust_b_update_delete_insert_ed5ce9fde20a006e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed5ce9fde20a006e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed5ce9fde20a006e)]
    fn reference_ed5ce9fde20a006e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed5ce9fde20a006e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67b9a5561ed0d8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67B9A5561ED0D8D6,
        GROUP_NAME,
        "count_pcre_b_math_ceil_math_67b9a5561ed0d8d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67b9a5561ed0d8d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67b9a5561ed0d8d6)]
    fn native_67b9a5561ed0d8d6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67b9a5561ed0d8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67b9a5561ed0d8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67B9A5561ED0D8D6,
        GROUP_NAME,
        "count_rust_b_math_ceil_math_67b9a5561ed0d8d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67b9a5561ed0d8d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67b9a5561ed0d8d6)]
    fn rust_67b9a5561ed0d8d6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67b9a5561ed0d8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67b9a5561ed0d8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67B9A5561ED0D8D6,
        GROUP_NAME,
        "count_rust_b_math_ceil_math_67b9a5561ed0d8d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67b9a5561ed0d8d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67b9a5561ed0d8d6)]
    fn reference_67b9a5561ed0d8d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67b9a5561ed0d8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3db31cc698ef7821(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DB31CC698EF7821,
        GROUP_NAME,
        "count_pcre_b_void_auto_const_3db31cc698ef7821"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::space_run(args = (8usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::alternating(args = (10usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3db31cc698ef7821)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3db31cc698ef7821)]
    fn native_3db31cc698ef7821(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3db31cc698ef7821"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db31cc698ef7821(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DB31CC698EF7821,
        GROUP_NAME,
        "count_rust_b_void_auto_const_3db31cc698ef7821"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db31cc698ef7821)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db31cc698ef7821)]
    fn rust_3db31cc698ef7821(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db31cc698ef7821"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db31cc698ef7821(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB31CC698EF7821,
        GROUP_NAME,
        "count_rust_b_void_auto_const_3db31cc698ef7821"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db31cc698ef7821)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db31cc698ef7821)]
    fn reference_3db31cc698ef7821(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db31cc698ef7821"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09db32a5b70948d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09DB32A5B70948D3,
        GROUP_NAME,
        "count_pcre_b_always_and_assign_09db32a5b70948d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09db32a5b70948d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09db32a5b70948d3)]
    fn native_09db32a5b70948d3(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09db32a5b70948d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09db32a5b70948d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09DB32A5B70948D3,
        GROUP_NAME,
        "count_rust_b_always_and_assign_09db32a5b70948d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09db32a5b70948d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09db32a5b70948d3)]
    fn rust_09db32a5b70948d3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09db32a5b70948d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09db32a5b70948d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09DB32A5B70948D3,
        GROUP_NAME,
        "count_rust_b_always_and_assign_09db32a5b70948d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09db32a5b70948d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09db32a5b70948d3)]
    fn reference_09db32a5b70948d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09db32a5b70948d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a7547006e7fa32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A7547006E7FA32F,
        GROUP_NAME,
        "count_pcre_b_artifact_artifact_stageles_7a7547006e7fa32f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a7547006e7fa32f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a7547006e7fa32f)]
    fn native_7a7547006e7fa32f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a7547006e7fa32f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a7547006e7fa32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A7547006E7FA32F,
        GROUP_NAME,
        "count_rust_b_artifact_artifact_stageles_7a7547006e7fa32f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a7547006e7fa32f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a7547006e7fa32f)]
    fn rust_7a7547006e7fa32f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a7547006e7fa32f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a7547006e7fa32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A7547006E7FA32F,
        GROUP_NAME,
        "count_rust_b_artifact_artifact_stageles_7a7547006e7fa32f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a7547006e7fa32f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a7547006e7fa32f)]
    fn reference_7a7547006e7fa32f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a7547006e7fa32f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b682498047715397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B682498047715397,
        GROUP_NAME,
        "count_pcre_b_parse_time_delta_b682498047715397"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b682498047715397)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b682498047715397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b682498047715397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b682498047715397)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b682498047715397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b682498047715397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b682498047715397)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b682498047715397)]
    #[bench::space_run(args = (8usize), setup = setup_native_b682498047715397)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b682498047715397)]
    #[bench::alternating(args = (10usize), setup = setup_native_b682498047715397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b682498047715397)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b682498047715397)]
    fn native_b682498047715397(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b682498047715397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b682498047715397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B682498047715397,
        GROUP_NAME,
        "count_rust_b_parse_time_delta_b682498047715397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b682498047715397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b682498047715397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b682498047715397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b682498047715397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b682498047715397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b682498047715397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b682498047715397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b682498047715397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b682498047715397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b682498047715397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b682498047715397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b682498047715397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b682498047715397)]
    fn rust_b682498047715397(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b682498047715397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b682498047715397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B682498047715397,
        GROUP_NAME,
        "count_rust_b_parse_time_delta_b682498047715397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b682498047715397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b682498047715397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b682498047715397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b682498047715397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b682498047715397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b682498047715397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b682498047715397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b682498047715397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b682498047715397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b682498047715397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b682498047715397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b682498047715397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b682498047715397)]
    fn reference_b682498047715397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b682498047715397"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fada2a5ce6893b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FADA2A5CE6893B2F,
        GROUP_NAME,
        "count_pcre_b_c_short_c_fada2a5ce6893b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fada2a5ce6893b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fada2a5ce6893b2f)]
    fn native_fada2a5ce6893b2f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fada2a5ce6893b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fada2a5ce6893b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FADA2A5CE6893B2F,
        GROUP_NAME,
        "count_rust_b_c_short_c_fada2a5ce6893b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fada2a5ce6893b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fada2a5ce6893b2f)]
    fn rust_fada2a5ce6893b2f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fada2a5ce6893b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fada2a5ce6893b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FADA2A5CE6893B2F,
        GROUP_NAME,
        "count_rust_b_c_short_c_fada2a5ce6893b2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fada2a5ce6893b2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fada2a5ce6893b2f)]
    fn reference_fada2a5ce6893b2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fada2a5ce6893b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca43de5b481faf5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA43DE5B481FAF5D,
        GROUP_NAME,
        "count_pcre_b_for_if_return_ca43de5b481faf5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca43de5b481faf5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca43de5b481faf5d)]
    fn native_ca43de5b481faf5d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca43de5b481faf5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca43de5b481faf5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA43DE5B481FAF5D,
        GROUP_NAME,
        "count_rust_b_for_if_return_ca43de5b481faf5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca43de5b481faf5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca43de5b481faf5d)]
    fn rust_ca43de5b481faf5d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca43de5b481faf5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca43de5b481faf5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA43DE5B481FAF5D,
        GROUP_NAME,
        "count_rust_b_for_if_return_ca43de5b481faf5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca43de5b481faf5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca43de5b481faf5d)]
    fn reference_ca43de5b481faf5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca43de5b481faf5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d72c7dfc82aa42c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D72C7DFC82AA42C4,
        GROUP_NAME,
        "count_pcre_b_break_case_continue_d72c7dfc82aa42c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d72c7dfc82aa42c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d72c7dfc82aa42c4)]
    fn native_d72c7dfc82aa42c4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d72c7dfc82aa42c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d72c7dfc82aa42c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D72C7DFC82AA42C4,
        GROUP_NAME,
        "count_rust_b_break_case_continue_d72c7dfc82aa42c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d72c7dfc82aa42c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d72c7dfc82aa42c4)]
    fn rust_d72c7dfc82aa42c4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d72c7dfc82aa42c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d72c7dfc82aa42c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D72C7DFC82AA42C4,
        GROUP_NAME,
        "count_rust_b_break_case_continue_d72c7dfc82aa42c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d72c7dfc82aa42c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d72c7dfc82aa42c4)]
    fn reference_d72c7dfc82aa42c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d72c7dfc82aa42c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_098fc7716ccbaf64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_098FC7716CCBAF64,
        GROUP_NAME,
        "count_pcre_b_addr_extract_bits_098fc7716ccbaf64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::space_run(args = (8usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::alternating(args = (10usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_098fc7716ccbaf64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_098fc7716ccbaf64)]
    fn native_098fc7716ccbaf64(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_098fc7716ccbaf64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_098fc7716ccbaf64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_098FC7716CCBAF64,
        GROUP_NAME,
        "count_rust_b_addr_extract_bits_098fc7716ccbaf64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_098fc7716ccbaf64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_098fc7716ccbaf64)]
    fn rust_098fc7716ccbaf64(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_098fc7716ccbaf64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_098fc7716ccbaf64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_098FC7716CCBAF64,
        GROUP_NAME,
        "count_rust_b_addr_extract_bits_098fc7716ccbaf64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_098fc7716ccbaf64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_098fc7716ccbaf64)]
    fn reference_098fc7716ccbaf64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_098fc7716ccbaf64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dffd82ea0585574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DFFD82EA0585574,
        GROUP_NAME,
        "count_pcre_b_math_acosh_math_2dffd82ea0585574"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dffd82ea0585574)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dffd82ea0585574)]
    fn native_2dffd82ea0585574(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dffd82ea0585574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dffd82ea0585574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DFFD82EA0585574,
        GROUP_NAME,
        "count_rust_b_math_acosh_math_2dffd82ea0585574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dffd82ea0585574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dffd82ea0585574)]
    fn rust_2dffd82ea0585574(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dffd82ea0585574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dffd82ea0585574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFFD82EA0585574,
        GROUP_NAME,
        "count_rust_b_math_acosh_math_2dffd82ea0585574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dffd82ea0585574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dffd82ea0585574)]
    fn reference_2dffd82ea0585574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dffd82ea0585574"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34f4d7d247b532e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34F4D7D247B532E2,
        GROUP_NAME,
        "count_pcre_b_chdir_createnewfile_cwd_34f4d7d247b532e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34f4d7d247b532e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34f4d7d247b532e2)]
    fn native_34f4d7d247b532e2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34f4d7d247b532e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34f4d7d247b532e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34F4D7D247B532E2,
        GROUP_NAME,
        "count_rust_b_chdir_createnewfile_cwd_34f4d7d247b532e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34f4d7d247b532e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34f4d7d247b532e2)]
    fn rust_34f4d7d247b532e2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34f4d7d247b532e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34f4d7d247b532e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34F4D7D247B532E2,
        GROUP_NAME,
        "count_rust_b_chdir_createnewfile_cwd_34f4d7d247b532e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34f4d7d247b532e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34f4d7d247b532e2)]
    fn reference_34f4d7d247b532e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34f4d7d247b532e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_520334e22a8f521d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_520334E22A8F521D,
        GROUP_NAME,
        "count_pcre_b_int_uint_float_520334e22a8f521d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_520334e22a8f521d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_520334e22a8f521d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_520334e22a8f521d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_520334e22a8f521d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_520334e22a8f521d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_520334e22a8f521d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_520334e22a8f521d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_520334e22a8f521d)]
    #[bench::space_run(args = (8usize), setup = setup_native_520334e22a8f521d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_520334e22a8f521d)]
    #[bench::alternating(args = (10usize), setup = setup_native_520334e22a8f521d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_520334e22a8f521d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_520334e22a8f521d)]
    fn native_520334e22a8f521d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_520334e22a8f521d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_520334e22a8f521d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_520334E22A8F521D,
        GROUP_NAME,
        "count_rust_b_int_uint_float_520334e22a8f521d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_520334e22a8f521d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_520334e22a8f521d)]
    fn rust_520334e22a8f521d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_520334e22a8f521d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_520334e22a8f521d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_520334E22A8F521D,
        GROUP_NAME,
        "count_rust_b_int_uint_float_520334e22a8f521d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_520334e22a8f521d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_520334e22a8f521d)]
    fn reference_520334e22a8f521d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_520334e22a8f521d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82a29a6ee6aad50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82A29A6EE6AAD50D,
        GROUP_NAME,
        "count_pcre_b_delay_debuggermanager_elap_82a29a6ee6aad50d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::space_run(args = (8usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::alternating(args = (10usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82a29a6ee6aad50d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82a29a6ee6aad50d)]
    fn native_82a29a6ee6aad50d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82a29a6ee6aad50d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82a29a6ee6aad50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82A29A6EE6AAD50D,
        GROUP_NAME,
        "count_rust_b_delay_debuggermanager_elap_82a29a6ee6aad50d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82a29a6ee6aad50d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82a29a6ee6aad50d)]
    fn rust_82a29a6ee6aad50d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82a29a6ee6aad50d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82a29a6ee6aad50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82A29A6EE6AAD50D,
        GROUP_NAME,
        "count_rust_b_delay_debuggermanager_elap_82a29a6ee6aad50d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82a29a6ee6aad50d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82a29a6ee6aad50d)]
    fn reference_82a29a6ee6aad50d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82a29a6ee6aad50d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a5435b86cb8bb0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A5435B86CB8BB0A,
        GROUP_NAME,
        "count_pcre_b_try_catch_finally_7a5435b86cb8bb0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a5435b86cb8bb0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a5435b86cb8bb0a)]
    fn native_7a5435b86cb8bb0a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a5435b86cb8bb0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a5435b86cb8bb0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A5435B86CB8BB0A,
        GROUP_NAME,
        "count_rust_b_try_catch_finally_7a5435b86cb8bb0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a5435b86cb8bb0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a5435b86cb8bb0a)]
    fn rust_7a5435b86cb8bb0a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a5435b86cb8bb0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a5435b86cb8bb0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A5435B86CB8BB0A,
        GROUP_NAME,
        "count_rust_b_try_catch_finally_7a5435b86cb8bb0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a5435b86cb8bb0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a5435b86cb8bb0a)]
    fn reference_7a5435b86cb8bb0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a5435b86cb8bb0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaba4c083543c064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EABA4C083543C064,
        GROUP_NAME,
        "count_pcre_b_open_type_val_eaba4c083543c064"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaba4c083543c064)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaba4c083543c064)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaba4c083543c064)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaba4c083543c064)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaba4c083543c064)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaba4c083543c064)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaba4c083543c064)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaba4c083543c064)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaba4c083543c064)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaba4c083543c064)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaba4c083543c064)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaba4c083543c064)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaba4c083543c064)]
    fn native_eaba4c083543c064(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaba4c083543c064"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaba4c083543c064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EABA4C083543C064,
        GROUP_NAME,
        "count_rust_b_open_type_val_eaba4c083543c064"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaba4c083543c064)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaba4c083543c064)]
    fn rust_eaba4c083543c064(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaba4c083543c064"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaba4c083543c064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EABA4C083543C064,
        GROUP_NAME,
        "count_rust_b_open_type_val_eaba4c083543c064"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaba4c083543c064)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaba4c083543c064)]
    fn reference_eaba4c083543c064(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaba4c083543c064"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84abae78c52601e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84ABAE78C52601E6,
        GROUP_NAME,
        "count_pcre_b_before_and_reset_84abae78c52601e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84abae78c52601e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84abae78c52601e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84abae78c52601e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84abae78c52601e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84abae78c52601e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84abae78c52601e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84abae78c52601e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84abae78c52601e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_84abae78c52601e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84abae78c52601e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_84abae78c52601e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84abae78c52601e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84abae78c52601e6)]
    fn native_84abae78c52601e6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84abae78c52601e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84abae78c52601e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84ABAE78C52601E6,
        GROUP_NAME,
        "count_rust_b_before_and_reset_84abae78c52601e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84abae78c52601e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84abae78c52601e6)]
    fn rust_84abae78c52601e6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84abae78c52601e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84abae78c52601e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84ABAE78C52601E6,
        GROUP_NAME,
        "count_rust_b_before_and_reset_84abae78c52601e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84abae78c52601e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84abae78c52601e6)]
    fn reference_84abae78c52601e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84abae78c52601e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e694fe00a310acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E694FE00A310ACB,
        GROUP_NAME,
        "count_pcre_b_add_call_concat_0e694fe00a310acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e694fe00a310acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e694fe00a310acb)]
    fn native_0e694fe00a310acb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e694fe00a310acb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e694fe00a310acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E694FE00A310ACB,
        GROUP_NAME,
        "count_rust_b_add_call_concat_0e694fe00a310acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e694fe00a310acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e694fe00a310acb)]
    fn rust_0e694fe00a310acb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e694fe00a310acb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e694fe00a310acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E694FE00A310ACB,
        GROUP_NAME,
        "count_rust_b_add_call_concat_0e694fe00a310acb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e694fe00a310acb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e694fe00a310acb)]
    fn reference_0e694fe00a310acb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e694fe00a310acb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fda237404399ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FDA237404399ACE,
        GROUP_NAME,
        "count_pcre_b_point3d_point3f_point3h_2fda237404399ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fda237404399ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fda237404399ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fda237404399ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fda237404399ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fda237404399ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fda237404399ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fda237404399ace)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fda237404399ace)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fda237404399ace)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fda237404399ace)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fda237404399ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fda237404399ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fda237404399ace)]
    fn native_2fda237404399ace(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fda237404399ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fda237404399ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FDA237404399ACE,
        GROUP_NAME,
        "count_rust_b_point3d_point3f_point3h_2fda237404399ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fda237404399ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fda237404399ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fda237404399ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fda237404399ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fda237404399ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fda237404399ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fda237404399ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fda237404399ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fda237404399ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fda237404399ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fda237404399ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fda237404399ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fda237404399ace)]
    fn rust_2fda237404399ace(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fda237404399ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fda237404399ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FDA237404399ACE,
        GROUP_NAME,
        "count_rust_b_point3d_point3f_point3h_2fda237404399ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fda237404399ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fda237404399ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fda237404399ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fda237404399ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fda237404399ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fda237404399ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fda237404399ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fda237404399ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fda237404399ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fda237404399ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fda237404399ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fda237404399ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fda237404399ace)]
    fn reference_2fda237404399ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fda237404399ace"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee6bdfb0a6320bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE6BDFB0A6320BF4,
        GROUP_NAME,
        "count_pcre_b_add_addall_cast_ee6bdfb0a6320bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee6bdfb0a6320bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee6bdfb0a6320bf4)]
    fn native_ee6bdfb0a6320bf4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee6bdfb0a6320bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee6bdfb0a6320bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE6BDFB0A6320BF4,
        GROUP_NAME,
        "count_rust_b_add_addall_cast_ee6bdfb0a6320bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee6bdfb0a6320bf4)]
    fn rust_ee6bdfb0a6320bf4(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee6bdfb0a6320bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee6bdfb0a6320bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE6BDFB0A6320BF4,
        GROUP_NAME,
        "count_rust_b_add_addall_cast_ee6bdfb0a6320bf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee6bdfb0a6320bf4)]
    fn reference_ee6bdfb0a6320bf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee6bdfb0a6320bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68a8bff940942dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68A8BFF940942DAC,
        GROUP_NAME,
        "count_pcre_b_bool_uchar_int_68a8bff940942dac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68a8bff940942dac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68a8bff940942dac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68a8bff940942dac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68a8bff940942dac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68a8bff940942dac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68a8bff940942dac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68a8bff940942dac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68a8bff940942dac)]
    #[bench::space_run(args = (8usize), setup = setup_native_68a8bff940942dac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68a8bff940942dac)]
    #[bench::alternating(args = (10usize), setup = setup_native_68a8bff940942dac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68a8bff940942dac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68a8bff940942dac)]
    fn native_68a8bff940942dac(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68a8bff940942dac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a8bff940942dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68A8BFF940942DAC,
        GROUP_NAME,
        "count_rust_b_bool_uchar_int_68a8bff940942dac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a8bff940942dac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a8bff940942dac)]
    fn rust_68a8bff940942dac(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a8bff940942dac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a8bff940942dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A8BFF940942DAC,
        GROUP_NAME,
        "count_rust_b_bool_uchar_int_68a8bff940942dac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a8bff940942dac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a8bff940942dac)]
    fn reference_68a8bff940942dac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a8bff940942dac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a2e224fac79e90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A2E224FAC79E90A,
        GROUP_NAME,
        "count_pcre_b_attributes_config_connect_6a2e224fac79e90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a2e224fac79e90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a2e224fac79e90a)]
    fn native_6a2e224fac79e90a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a2e224fac79e90a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a2e224fac79e90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A2E224FAC79E90A,
        GROUP_NAME,
        "count_rust_b_attributes_config_connect_6a2e224fac79e90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a2e224fac79e90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a2e224fac79e90a)]
    fn rust_6a2e224fac79e90a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a2e224fac79e90a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a2e224fac79e90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A2E224FAC79E90A,
        GROUP_NAME,
        "count_rust_b_attributes_config_connect_6a2e224fac79e90a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a2e224fac79e90a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a2e224fac79e90a)]
    fn reference_6a2e224fac79e90a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a2e224fac79e90a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3eccf99ee787ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3ECCF99EE787AC0,
        GROUP_NAME,
        "count_pcre_b_bin_base64_to_b3eccf99ee787ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3eccf99ee787ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3eccf99ee787ac0)]
    fn native_b3eccf99ee787ac0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3eccf99ee787ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3eccf99ee787ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3ECCF99EE787AC0,
        GROUP_NAME,
        "count_rust_b_bin_base64_to_b3eccf99ee787ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3eccf99ee787ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3eccf99ee787ac0)]
    fn rust_b3eccf99ee787ac0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3eccf99ee787ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3eccf99ee787ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3ECCF99EE787AC0,
        GROUP_NAME,
        "count_rust_b_bin_base64_to_b3eccf99ee787ac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3eccf99ee787ac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3eccf99ee787ac0)]
    fn reference_b3eccf99ee787ac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3eccf99ee787ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56e87c8451d65911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56E87C8451D65911,
        GROUP_NAME,
        "count_pcre_bstd_in_out_err_56e87c8451d65911"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56e87c8451d65911)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56e87c8451d65911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56e87c8451d65911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56e87c8451d65911)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56e87c8451d65911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56e87c8451d65911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56e87c8451d65911)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56e87c8451d65911)]
    #[bench::space_run(args = (8usize), setup = setup_native_56e87c8451d65911)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56e87c8451d65911)]
    #[bench::alternating(args = (10usize), setup = setup_native_56e87c8451d65911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56e87c8451d65911)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56e87c8451d65911)]
    fn native_56e87c8451d65911(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56e87c8451d65911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56e87c8451d65911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56E87C8451D65911,
        GROUP_NAME,
        "count_rust_bstd_in_out_err_56e87c8451d65911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56e87c8451d65911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56e87c8451d65911)]
    fn rust_56e87c8451d65911(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56e87c8451d65911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56e87c8451d65911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56E87C8451D65911,
        GROUP_NAME,
        "count_rust_bstd_in_out_err_56e87c8451d65911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56e87c8451d65911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56e87c8451d65911)]
    fn reference_56e87c8451d65911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56e87c8451d65911"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1617a2cf2f2edb2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1617A2CF2F2EDB2B,
        GROUP_NAME,
        "count_pcre_b_debug_debug_b_1617a2cf2f2edb2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1617a2cf2f2edb2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1617a2cf2f2edb2b)]
    fn native_1617a2cf2f2edb2b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1617a2cf2f2edb2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1617a2cf2f2edb2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1617A2CF2F2EDB2B,
        GROUP_NAME,
        "count_rust_b_debug_debug_b_1617a2cf2f2edb2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1617a2cf2f2edb2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1617a2cf2f2edb2b)]
    fn rust_1617a2cf2f2edb2b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1617a2cf2f2edb2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1617a2cf2f2edb2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1617A2CF2F2EDB2B,
        GROUP_NAME,
        "count_rust_b_debug_debug_b_1617a2cf2f2edb2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1617a2cf2f2edb2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1617a2cf2f2edb2b)]
    fn reference_1617a2cf2f2edb2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1617a2cf2f2edb2b"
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
                criterion::BenchmarkId::new(NATIVE_E043BDE24BD32ED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e043bde24bd32ed9(regime);
                    bencher.iter(|| native_e043bde24bd32ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E043BDE24BD32ED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e043bde24bd32ed9(regime);
                    bencher.iter(|| rust_e043bde24bd32ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E043BDE24BD32ED9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e043bde24bd32ed9(regime);
                    bencher.iter(|| reference_e043bde24bd32ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA063DAE22E35A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea063dae22e35a60(regime);
                    bencher.iter(|| native_ea063dae22e35a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA063DAE22E35A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea063dae22e35a60(regime);
                    bencher.iter(|| rust_ea063dae22e35a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA063DAE22E35A60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea063dae22e35a60(regime);
                    bencher.iter(|| reference_ea063dae22e35a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE554E81399FADEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee554e81399fadef(regime);
                    bencher.iter(|| native_ee554e81399fadef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE554E81399FADEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee554e81399fadef(regime);
                    bencher.iter(|| rust_ee554e81399fadef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE554E81399FADEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee554e81399fadef(regime);
                    bencher.iter(|| reference_ee554e81399fadef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6E274277A420DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6e274277a420da5(regime);
                    bencher.iter(|| native_f6e274277a420da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6E274277A420DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6e274277a420da5(regime);
                    bencher.iter(|| rust_f6e274277a420da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6E274277A420DA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6e274277a420da5(regime);
                    bencher.iter(|| reference_f6e274277a420da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EDB98CE6DA72F6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0edb98ce6da72f6a(regime);
                    bencher.iter(|| native_0edb98ce6da72f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EDB98CE6DA72F6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0edb98ce6da72f6a(regime);
                    bencher.iter(|| rust_0edb98ce6da72f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EDB98CE6DA72F6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0edb98ce6da72f6a(regime);
                    bencher.iter(|| reference_0edb98ce6da72f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C3BCEF2B0B65EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c3bcef2b0b65eb9(regime);
                    bencher.iter(|| native_5c3bcef2b0b65eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C3BCEF2B0B65EB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c3bcef2b0b65eb9(regime);
                    bencher.iter(|| rust_5c3bcef2b0b65eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C3BCEF2B0B65EB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c3bcef2b0b65eb9(regime);
                    bencher.iter(|| reference_5c3bcef2b0b65eb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCE4E1AC100C9534.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dce4e1ac100c9534(regime);
                    bencher.iter(|| native_dce4e1ac100c9534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCE4E1AC100C9534.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dce4e1ac100c9534(regime);
                    bencher.iter(|| rust_dce4e1ac100c9534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCE4E1AC100C9534.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dce4e1ac100c9534(regime);
                    bencher.iter(|| reference_dce4e1ac100c9534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED5CE9FDE20A006E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed5ce9fde20a006e(regime);
                    bencher.iter(|| native_ed5ce9fde20a006e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED5CE9FDE20A006E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed5ce9fde20a006e(regime);
                    bencher.iter(|| rust_ed5ce9fde20a006e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED5CE9FDE20A006E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed5ce9fde20a006e(regime);
                    bencher.iter(|| reference_ed5ce9fde20a006e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67B9A5561ED0D8D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67b9a5561ed0d8d6(regime);
                    bencher.iter(|| native_67b9a5561ed0d8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67B9A5561ED0D8D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67b9a5561ed0d8d6(regime);
                    bencher.iter(|| rust_67b9a5561ed0d8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67B9A5561ED0D8D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67b9a5561ed0d8d6(regime);
                    bencher.iter(|| reference_67b9a5561ed0d8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DB31CC698EF7821.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3db31cc698ef7821(regime);
                    bencher.iter(|| native_3db31cc698ef7821(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB31CC698EF7821.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db31cc698ef7821(regime);
                    bencher.iter(|| rust_3db31cc698ef7821(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB31CC698EF7821.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db31cc698ef7821(regime);
                    bencher.iter(|| reference_3db31cc698ef7821(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09DB32A5B70948D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09db32a5b70948d3(regime);
                    bencher.iter(|| native_09db32a5b70948d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09DB32A5B70948D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09db32a5b70948d3(regime);
                    bencher.iter(|| rust_09db32a5b70948d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09DB32A5B70948D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09db32a5b70948d3(regime);
                    bencher.iter(|| reference_09db32a5b70948d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A7547006E7FA32F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a7547006e7fa32f(regime);
                    bencher.iter(|| native_7a7547006e7fa32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A7547006E7FA32F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a7547006e7fa32f(regime);
                    bencher.iter(|| rust_7a7547006e7fa32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A7547006E7FA32F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a7547006e7fa32f(regime);
                    bencher.iter(|| reference_7a7547006e7fa32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B682498047715397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b682498047715397(regime);
                    bencher.iter(|| native_b682498047715397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B682498047715397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b682498047715397(regime);
                    bencher.iter(|| rust_b682498047715397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B682498047715397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b682498047715397(regime);
                    bencher.iter(|| reference_b682498047715397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FADA2A5CE6893B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fada2a5ce6893b2f(regime);
                    bencher.iter(|| native_fada2a5ce6893b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FADA2A5CE6893B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fada2a5ce6893b2f(regime);
                    bencher.iter(|| rust_fada2a5ce6893b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FADA2A5CE6893B2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fada2a5ce6893b2f(regime);
                    bencher.iter(|| reference_fada2a5ce6893b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA43DE5B481FAF5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca43de5b481faf5d(regime);
                    bencher.iter(|| native_ca43de5b481faf5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA43DE5B481FAF5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca43de5b481faf5d(regime);
                    bencher.iter(|| rust_ca43de5b481faf5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA43DE5B481FAF5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca43de5b481faf5d(regime);
                    bencher.iter(|| reference_ca43de5b481faf5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D72C7DFC82AA42C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d72c7dfc82aa42c4(regime);
                    bencher.iter(|| native_d72c7dfc82aa42c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D72C7DFC82AA42C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d72c7dfc82aa42c4(regime);
                    bencher.iter(|| rust_d72c7dfc82aa42c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D72C7DFC82AA42C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d72c7dfc82aa42c4(regime);
                    bencher.iter(|| reference_d72c7dfc82aa42c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_098FC7716CCBAF64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_098fc7716ccbaf64(regime);
                    bencher.iter(|| native_098fc7716ccbaf64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_098FC7716CCBAF64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_098fc7716ccbaf64(regime);
                    bencher.iter(|| rust_098fc7716ccbaf64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_098FC7716CCBAF64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_098fc7716ccbaf64(regime);
                    bencher.iter(|| reference_098fc7716ccbaf64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DFFD82EA0585574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dffd82ea0585574(regime);
                    bencher.iter(|| native_2dffd82ea0585574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFFD82EA0585574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dffd82ea0585574(regime);
                    bencher.iter(|| rust_2dffd82ea0585574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFFD82EA0585574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dffd82ea0585574(regime);
                    bencher.iter(|| reference_2dffd82ea0585574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34F4D7D247B532E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34f4d7d247b532e2(regime);
                    bencher.iter(|| native_34f4d7d247b532e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34F4D7D247B532E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34f4d7d247b532e2(regime);
                    bencher.iter(|| rust_34f4d7d247b532e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34F4D7D247B532E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34f4d7d247b532e2(regime);
                    bencher.iter(|| reference_34f4d7d247b532e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_520334E22A8F521D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_520334e22a8f521d(regime);
                    bencher.iter(|| native_520334e22a8f521d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_520334E22A8F521D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_520334e22a8f521d(regime);
                    bencher.iter(|| rust_520334e22a8f521d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_520334E22A8F521D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_520334e22a8f521d(regime);
                    bencher.iter(|| reference_520334e22a8f521d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82A29A6EE6AAD50D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82a29a6ee6aad50d(regime);
                    bencher.iter(|| native_82a29a6ee6aad50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82A29A6EE6AAD50D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82a29a6ee6aad50d(regime);
                    bencher.iter(|| rust_82a29a6ee6aad50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82A29A6EE6AAD50D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82a29a6ee6aad50d(regime);
                    bencher.iter(|| reference_82a29a6ee6aad50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A5435B86CB8BB0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a5435b86cb8bb0a(regime);
                    bencher.iter(|| native_7a5435b86cb8bb0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A5435B86CB8BB0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a5435b86cb8bb0a(regime);
                    bencher.iter(|| rust_7a5435b86cb8bb0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A5435B86CB8BB0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a5435b86cb8bb0a(regime);
                    bencher.iter(|| reference_7a5435b86cb8bb0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EABA4C083543C064.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaba4c083543c064(regime);
                    bencher.iter(|| native_eaba4c083543c064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EABA4C083543C064.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaba4c083543c064(regime);
                    bencher.iter(|| rust_eaba4c083543c064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EABA4C083543C064.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaba4c083543c064(regime);
                    bencher.iter(|| reference_eaba4c083543c064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84ABAE78C52601E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84abae78c52601e6(regime);
                    bencher.iter(|| native_84abae78c52601e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84ABAE78C52601E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84abae78c52601e6(regime);
                    bencher.iter(|| rust_84abae78c52601e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84ABAE78C52601E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84abae78c52601e6(regime);
                    bencher.iter(|| reference_84abae78c52601e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E694FE00A310ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e694fe00a310acb(regime);
                    bencher.iter(|| native_0e694fe00a310acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E694FE00A310ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e694fe00a310acb(regime);
                    bencher.iter(|| rust_0e694fe00a310acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E694FE00A310ACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e694fe00a310acb(regime);
                    bencher.iter(|| reference_0e694fe00a310acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FDA237404399ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fda237404399ace(regime);
                    bencher.iter(|| native_2fda237404399ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FDA237404399ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fda237404399ace(regime);
                    bencher.iter(|| rust_2fda237404399ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FDA237404399ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fda237404399ace(regime);
                    bencher.iter(|| reference_2fda237404399ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE6BDFB0A6320BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee6bdfb0a6320bf4(regime);
                    bencher.iter(|| native_ee6bdfb0a6320bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE6BDFB0A6320BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee6bdfb0a6320bf4(regime);
                    bencher.iter(|| rust_ee6bdfb0a6320bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE6BDFB0A6320BF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee6bdfb0a6320bf4(regime);
                    bencher.iter(|| reference_ee6bdfb0a6320bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68A8BFF940942DAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68a8bff940942dac(regime);
                    bencher.iter(|| native_68a8bff940942dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A8BFF940942DAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a8bff940942dac(regime);
                    bencher.iter(|| rust_68a8bff940942dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A8BFF940942DAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a8bff940942dac(regime);
                    bencher.iter(|| reference_68a8bff940942dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A2E224FAC79E90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a2e224fac79e90a(regime);
                    bencher.iter(|| native_6a2e224fac79e90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A2E224FAC79E90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a2e224fac79e90a(regime);
                    bencher.iter(|| rust_6a2e224fac79e90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A2E224FAC79E90A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a2e224fac79e90a(regime);
                    bencher.iter(|| reference_6a2e224fac79e90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3ECCF99EE787AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3eccf99ee787ac0(regime);
                    bencher.iter(|| native_b3eccf99ee787ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3ECCF99EE787AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3eccf99ee787ac0(regime);
                    bencher.iter(|| rust_b3eccf99ee787ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3ECCF99EE787AC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3eccf99ee787ac0(regime);
                    bencher.iter(|| reference_b3eccf99ee787ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56E87C8451D65911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56e87c8451d65911(regime);
                    bencher.iter(|| native_56e87c8451d65911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56E87C8451D65911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56e87c8451d65911(regime);
                    bencher.iter(|| rust_56e87c8451d65911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56E87C8451D65911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56e87c8451d65911(regime);
                    bencher.iter(|| reference_56e87c8451d65911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1617A2CF2F2EDB2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1617a2cf2f2edb2b(regime);
                    bencher.iter(|| native_1617a2cf2f2edb2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1617A2CF2F2EDB2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1617a2cf2f2edb2b(regime);
                    bencher.iter(|| rust_1617a2cf2f2edb2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1617A2CF2F2EDB2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1617a2cf2f2edb2b(regime);
                    bencher.iter(|| reference_1617a2cf2f2edb2b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E043BDE24BD32ED9 , RUST_E043BDE24BD32ED9 , REFERENCE_E043BDE24BD32ED9 , NATIVE_EA063DAE22E35A60 , RUST_EA063DAE22E35A60 , REFERENCE_EA063DAE22E35A60 , NATIVE_EE554E81399FADEF , RUST_EE554E81399FADEF , REFERENCE_EE554E81399FADEF , NATIVE_F6E274277A420DA5 , RUST_F6E274277A420DA5 , REFERENCE_F6E274277A420DA5 , NATIVE_0EDB98CE6DA72F6A , RUST_0EDB98CE6DA72F6A , REFERENCE_0EDB98CE6DA72F6A , NATIVE_5C3BCEF2B0B65EB9 , RUST_5C3BCEF2B0B65EB9 , REFERENCE_5C3BCEF2B0B65EB9 , NATIVE_DCE4E1AC100C9534 , RUST_DCE4E1AC100C9534 , REFERENCE_DCE4E1AC100C9534 , NATIVE_ED5CE9FDE20A006E , RUST_ED5CE9FDE20A006E , REFERENCE_ED5CE9FDE20A006E , NATIVE_67B9A5561ED0D8D6 , RUST_67B9A5561ED0D8D6 , REFERENCE_67B9A5561ED0D8D6 , NATIVE_3DB31CC698EF7821 , RUST_3DB31CC698EF7821 , REFERENCE_3DB31CC698EF7821 , NATIVE_09DB32A5B70948D3 , RUST_09DB32A5B70948D3 , REFERENCE_09DB32A5B70948D3 , NATIVE_7A7547006E7FA32F , RUST_7A7547006E7FA32F , REFERENCE_7A7547006E7FA32F , NATIVE_B682498047715397 , RUST_B682498047715397 , REFERENCE_B682498047715397 , NATIVE_FADA2A5CE6893B2F , RUST_FADA2A5CE6893B2F , REFERENCE_FADA2A5CE6893B2F , NATIVE_CA43DE5B481FAF5D , RUST_CA43DE5B481FAF5D , REFERENCE_CA43DE5B481FAF5D , NATIVE_D72C7DFC82AA42C4 , RUST_D72C7DFC82AA42C4 , REFERENCE_D72C7DFC82AA42C4 , NATIVE_098FC7716CCBAF64 , RUST_098FC7716CCBAF64 , REFERENCE_098FC7716CCBAF64 , NATIVE_2DFFD82EA0585574 , RUST_2DFFD82EA0585574 , REFERENCE_2DFFD82EA0585574 , NATIVE_34F4D7D247B532E2 , RUST_34F4D7D247B532E2 , REFERENCE_34F4D7D247B532E2 , NATIVE_520334E22A8F521D , RUST_520334E22A8F521D , REFERENCE_520334E22A8F521D , NATIVE_82A29A6EE6AAD50D , RUST_82A29A6EE6AAD50D , REFERENCE_82A29A6EE6AAD50D , NATIVE_7A5435B86CB8BB0A , RUST_7A5435B86CB8BB0A , REFERENCE_7A5435B86CB8BB0A , NATIVE_EABA4C083543C064 , RUST_EABA4C083543C064 , REFERENCE_EABA4C083543C064 , NATIVE_84ABAE78C52601E6 , RUST_84ABAE78C52601E6 , REFERENCE_84ABAE78C52601E6 , NATIVE_0E694FE00A310ACB , RUST_0E694FE00A310ACB , REFERENCE_0E694FE00A310ACB , NATIVE_2FDA237404399ACE , RUST_2FDA237404399ACE , REFERENCE_2FDA237404399ACE , NATIVE_EE6BDFB0A6320BF4 , RUST_EE6BDFB0A6320BF4 , REFERENCE_EE6BDFB0A6320BF4 , NATIVE_68A8BFF940942DAC , RUST_68A8BFF940942DAC , REFERENCE_68A8BFF940942DAC , NATIVE_6A2E224FAC79E90A , RUST_6A2E224FAC79E90A , REFERENCE_6A2E224FAC79E90A , NATIVE_B3ECCF99EE787AC0 , RUST_B3ECCF99EE787AC0 , REFERENCE_B3ECCF99EE787AC0 , NATIVE_56E87C8451D65911 , RUST_56E87C8451D65911 , REFERENCE_56E87C8451D65911 , NATIVE_1617A2CF2F2EDB2B , RUST_1617A2CF2F2EDB2B , REFERENCE_1617A2CF2F2EDB2B] , } , } ,);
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
