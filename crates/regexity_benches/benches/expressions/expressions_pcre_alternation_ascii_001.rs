//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_001";
regexity::regex!(Native0, "(bash|zsh|fish|pwsh)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(bash|zsh|fish|pwsh)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(feed|rss|rdf|atom|xml)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(feed|rss|rdf|atom|xml)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(powershell|cmd|python|bash|\\.exe)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(powershell|cmd|python|bash|\\.exe)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(Windows|Android|WeTab|Maemo|Web0S)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(Windows|Android|WeTab|Maemo|Web0S)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(AGkAbQBlAC4AcwBsAGUAZQBwA|aW1lLnNsZWVw|dABpAG0AZQAuAHMAbABlAGUAcA|dGltZS5zbGVlc|QAaQBtAGUALgBzAGwAZQBlAHAA|RpbWUuc2xlZX)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(AGkAbQBlAC4AcwBsAGUAZQBwA|aW1lLnNsZWVw|dABpAG0AZQAuAHMAbABlAGUAcA|dGltZS5zbGVlc|QAaQBtAGUALgBzAGwAZQBlAHAA|RpbWUuc2xlZX)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(AGQAZABfAGgAZQBhAGQAZQByA|EAZABkAF8AaABlAGEAZABlAHIA|FkZF9oZWFkZX|YQBkAGQAXwBoAGUAYQBkAGUAcg|YWRkX2hlYWRlc|ZGRfaGVhZGVy)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(AGQAZABfAGgAZQBhAGQAZQByA|EAZABkAF8AaABlAGEAZABlAHIA|FkZF9oZWFkZX|YQBkAGQAXwBoAGUAYQBkAGUAcg|YWRkX2hlYWRlc|ZGRfaGVhZGVy)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(AHAAbABpAHMAdA|cGxpc3|PABwAGwAaQBzAHQA|PHBsaXN0|wAcABsAGkAcwB0A|xwbGlzd)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(AHAAbABpAHMAdA|cGxpc3|PABwAGwAaQBzAHQA|PHBsaXN0|wAcABsAGkAcwB0A|xwbGlzd)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(AGkAYgByAGEAcgB5A|aWJyYXJ5|TABpAGIAcgBhAHIAeQ|TGlicmFye|wAaQBiAHIAYQByAHkA|xpYnJhcn)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(AGkAYgByAGEAcgB5A|aWJyYXJ5|TABpAGIAcgBhAHIAeQ|TGlicmFye|wAaQBiAHIAYQByAHkA|xpYnJhcn)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\+|-|/|\\*|mod|\\*\\*)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\+|-|/|\\*|mod|\\*\\*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(cookie|key|token|password|passphrase|auth)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(cookie|key|token|password|passphrase|auth)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(AHQAYQByAHQASQBuAHQAZQByAHYAYQBsA|dGFydEludGVydmFs|MAdABhAHIAdABJAG4AdABlAHIAdgBhAGwA|N0YXJ0SW50ZXJ2YW|U3RhcnRJbnRlcnZhb|UwB0AGEAcgB0AEkAbgB0AGUAcgB2AGEAbA)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(AHQAYQByAHQASQBuAHQAZQByAHYAYQBsA|dGFydEludGVydmFs|MAdABhAHIAdABJAG4AdABlAHIAdgBhAGwA|N0YXJ0SW50ZXJ2YW|U3RhcnRJbnRlcnZhb|UwB0AGEAcgB0AEkAbgB0AGUAcgB2AGEAbA)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(4AYwBvAG4AbgBlAGMAdAAoACgA|5jb25uZWN0KC|AGMAbwBuAG4AZQBjAHQAKAAoA|LgBjAG8AbgBuAGUAYwB0ACgAKA|LmNvbm5lY3QoK|Y29ubmVjdCgo)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(4AYwBvAG4AbgBlAGMAdAAoACgA|5jb25uZWN0KC|AGMAbwBuAG4AZQBjAHQAKAAoA|LgBjAG8AbgBuAGUAYwB0ACgAKA|LmNvbm5lY3QoK|Y29ubmVjdCgo)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(AHUAbgBBAHQATABvAGEAZA|dW5BdExvYW|IAdQBuAEEAdABMAG8AYQBkA|J1bkF0TG9hZ|UgB1AG4AQQB0AEwAbwBhAGQA|UnVuQXRMb2Fk)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(AHUAbgBBAHQATABvAGEAZA|dW5BdExvYW|IAdQBuAEEAdABMAG8AYQBkA|J1bkF0TG9hZ|UgB1AG4AQQB0AEwAbwBhAGQA|UnVuQXRMb2Fk)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(AAQQBZAEwATwBBAEQAXwBCAEEAUwBFADYANA|AEEAWQBMAE8AQQBEAF8AQgBBAFMARQA2ADQA|BBWUxPQURfQkFTRTY0|QVlMT0FEX0JBU0U2N|UABBAFkATABPAEEARABfAEIAQQBTAEUANgA0A|UEFZTE9BRF9CQVNFNj)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(AAQQBZAEwATwBBAEQAXwBCAEEAUwBFADYANA|AEEAWQBMAE8AQQBEAF8AQgBBAFMARQA2ADQA|BBWUxPQURfQkFTRTY0|QVlMT0FEX0JBU0U2N|UABBAFkATABPAEEARABfAEIAQQBTAEUANgA0A|UEFZTE9BRF9CQVNFNj)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(hiptop|avantgo|plucker|xiino|blazer|elaine)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(hiptop|avantgo|plucker|xiino|blazer|elaine)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(AG8AYwBrAGUAdAAuAFMATwBDAEsAXwBTAFQAUgBFAEEATQ|b2NrZXQuU09DS19TVFJFQU|c29ja2V0LlNPQ0tfU1RSRUFN|cwBvAGMAawBlAHQALgBTAE8AQwBLAF8AUwBUAFIARQBBAE0A|MAbwBjAGsAZQB0AC4AUwBPAEMASwBfAFMAVABSAEUAQQBNA|NvY2tldC5TT0NLX1NUUkVBT)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(AG8AYwBrAGUAdAAuAFMATwBDAEsAXwBTAFQAUgBFAEEATQ|b2NrZXQuU09DS19TVFJFQU|c29ja2V0LlNPQ0tfU1RSRUFN|cwBvAGMAawBlAHQALgBTAE8AQwBLAF8AUwBUAFIARQBBAE0A|MAbwBjAGsAZQB0AC4AUwBPAEMASwBfAFMAVABSAEUAQQBNA|NvY2tldC5TT0NLX1NUUkVBT)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(4AcgBlAGMAdg|5yZWN2|AHIAZQBjAHYA|cmVjd|LgByAGUAYwB2A|LnJlY3)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(4AcgBlAGMAdg|5yZWN2|AHIAZQBjAHYA|cmVjd|LgByAGUAYwB2A|LnJlY3)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(AHUAYgBwAHIAbwBjAGUAcwBzA|c3VicHJvY2Vzc|cwB1AGIAcAByAG8AYwBlAHMAcw|dWJwcm9jZXNz|MAdQBiAHAAcgBvAGMAZQBzAHMA|N1YnByb2Nlc3)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(AHUAYgBwAHIAbwBjAGUAcwBzA|c3VicHJvY2Vzc|cwB1AGIAcAByAG8AYwBlAHMAcw|dWJwcm9jZXNz|MAdQBiAHAAcgBvAGMAZQBzAHMA|N1YnByb2Nlc3)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(AAcgBvAGcAcgBhAG0AQQByAGcAdQBtAGUAbgB0AHMA|AHIAbwBnAHIAYQBtAEEAcgBnAHUAbQBlAG4AdABzA|Byb2dyYW1Bcmd1bWVudH|cm9ncmFtQXJndW1lbnRz|UAByAG8AZwByAGEAbQBBAHIAZwB1AG0AZQBuAHQAcw|UHJvZ3JhbUFyZ3VtZW50c)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(AAcgBvAGcAcgBhAG0AQQByAGcAdQBtAGUAbgB0AHMA|AHIAbwBnAHIAYQBtAEEAcgBnAHUAbQBlAG4AdABzA|Byb2dyYW1Bcmd1bWVudH|cm9ncmFtQXJndW1lbnRz|UAByAG8AZwByAGEAbQBBAHIAZwB1AG0AZQBuAHQAcw|UHJvZ3JhbUFyZ3VtZW50c)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(AGUAdABfAGwAYQB1AG4AYwBoAF8AYQBnAGUAbgB0AF8AZABpAHIAZQBjAHQAbwByAHkA|cAZQB0AF8AbABhAHUAbgBjAGgAXwBhAGcAZQBuAHQAXwBkAGkAcgBlAGMAdABvAHIAeQ|dldF9sYXVuY2hfYWdlbnRfZGlyZWN0b3J5|Z2V0X2xhdW5jaF9hZ2VudF9kaXJlY3Rvcn|ZwBlAHQAXwBsAGEAdQBuAGMAaABfAGEAZwBlAG4AdABfAGQAaQByAGUAYwB0AG8AcgB5A|ZXRfbGF1bmNoX2FnZW50X2RpcmVjdG9ye)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(AGUAdABfAGwAYQB1AG4AYwBoAF8AYQBnAGUAbgB0AF8AZABpAHIAZQBjAHQAbwByAHkA|cAZQB0AF8AbABhAHUAbgBjAGgAXwBhAGcAZQBuAHQAXwBkAGkAcgBlAGMAdABvAHIAeQ|dldF9sYXVuY2hfYWdlbnRfZGlyZWN0b3J5|Z2V0X2xhdW5jaF9hZ2VudF9kaXJlY3Rvcn|ZwBlAHQAXwBsAGEAdQBuAGMAaABfAGEAZwBlAG4AdABfAGQAaQByAGUAYwB0AG8AcgB5A|ZXRfbGF1bmNoX2FnZW50X2RpcmVjdG9ye)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(javascript|jscript|ecmascript|xml|html|text/)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(javascript|jscript|ecmascript|xml|html|text/)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(AHYAaQBsAE8AUwBYA|dmlsT1NY|RQB2AGkAbABPAFMAWA|RXZpbE9TW|UAdgBpAGwATwBTAFgA|V2aWxPU1)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(AHYAaQBsAE8AUwBYA|dmlsT1NY|RQB2AGkAbABPAFMAWA|RXZpbE9TW|UAdgBpAGwATwBTAFgA|V2aWxPU1)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(Player FM|Pocket Casts|DoggCatcher|Spotify|MediaMonkey|MediaGo|BashPodder)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(Player FM|Pocket Casts|DoggCatcher|Spotify|MediaMonkey|MediaGo|BashPodder)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(zip|tar|tar\\.gz|tgz|gz|tar\\.bz2|tbz|tbz2|tb2|bz2)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(zip|tar|tar\\.gz|tgz|gz|tar\\.bz2|tbz|tbz2|tb2|bz2)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "([0-9\\.]+)(k|m|g|b|kb|mb|gb)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "([0-9\\.]+)(k|m|g|b|kb|mb|gb)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(([0-9]:)?)(([0-5][0-9]|[0-9])?):[0-5][0-9]",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(([0-9]:)?)(([0-5][0-9]|[0-9])?):[0-5][0-9]",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(HomePod)(?:;| Simulator;)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(HomePod)(?:;| Simulator;)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(iPhone)(?:;| Simulator;)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(iPhone)(?:;| Simulator;)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(Apple Watch)(?:;| Simulator;)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(Apple Watch)(?:;| Simulator;)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(iPad)(?:;| Simulator;)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(iPad)(?:;| Simulator;)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(iPod)(?:;| touch;| Simulator;)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(iPod)(?:;| touch;| Simulator;)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "((downloads|\\.dl)\\.|//)sourceforge",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "((downloads|\\.dl)\\.|//)sourceforge",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3014usize,
        id: "f44f889bff58af9b",
        pattern: "(bash|zsh|fish|pwsh)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 3056usize,
        id: "7af45fe731d27318",
        pattern: "(feed|rss|rdf|atom|xml)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/SimplePie/src/Locator.php",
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
        index: 3171usize,
        id: "8807a388e096dd83",
        pattern: "(powershell|cmd|python|bash|\\.exe)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-1000006/cve-2018-1000006.rules",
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
        index: 2261usize,
        id: "fb0487e85e8a8915",
        pattern: "(Windows|Android|WeTab|Maemo|Web0S)",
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
        index: 1801usize,
        id: "122d4b21338adbdf",
        pattern: "(AGkAbQBlAC4AcwBsAGUAZQBwA|aW1lLnNsZWVw|dABpAG0AZQAuAHMAbABlAGUAcA|dGltZS5zbGVlc|QAaQBtAGUALgBzAGwAZQBlAHAA|RpbWUuc2xlZX)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_python_reverse_shell.yara",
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
        index: 1798usize,
        id: "2304462f31775485",
        pattern: "(AGQAZABfAGgAZQBhAGQAZQByA|EAZABkAF8AaABlAGEAZABlAHIA|FkZF9oZWFkZX|YQBkAGQAXwBoAGUAYQBkAGUAcg|YWRkX2hlYWRlc|ZGRfaGVhZGVy)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_malware_MacOS_plist_suspicious.yar",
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
        index: 1802usize,
        id: "27f087ab4cc653fb",
        pattern: "(AHAAbABpAHMAdA|cGxpc3|PABwAGwAaQBzAHQA|PHBsaXN0|wAcABsAGkAcwB0A|xwbGlzd)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_pyagent_persistence.yar",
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
        index: 1800usize,
        id: "2e157c11d23f5f52",
        pattern: "(AGkAYgByAGEAcgB5A|aWJyYXJ5|TABpAGIAcgBhAHIAeQ|TGlicmFye|wAaQBiAHIAYQByAHkA|xpYnJhcn)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_pyagent_persistence.yar",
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
        index: 2608usize,
        id: "351eae1329632279",
        pattern: "(\\+|-|/|\\*|mod|\\*\\*)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 3034usize,
        id: "59009251dc1cd069",
        pattern: "(cookie|key|token|password|passphrase|auth)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/ENV/sensitive.rb",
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
        index: 1803usize,
        id: "655c0cc9a8cddf41",
        pattern: "(AHQAYQByAHQASQBuAHQAZQByAHYAYQBsA|dGFydEludGVydmFs|MAdABhAHIAdABJAG4AdABlAHIAdgBhAGwA|N0YXJ0SW50ZXJ2YW|U3RhcnRJbnRlcnZhb|UwB0AGEAcgB0AEkAbgB0AGUAcgB2AGEAbA)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_pyagent_persistence.yar",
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
        index: 756usize,
        id: "665e561e79bc20b7",
        pattern: "(4AYwBvAG4AbgBlAGMAdAAoACgA|5jb25uZWN0KC|AGMAbwBuAG4AZQBjAHQAKAAoA|LgBjAG8AbgBuAGUAYwB0ACgAKA|LmNvbm5lY3QoK|Y29ubmVjdCgo)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_python_reverse_shell.yara",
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
        index: 1805usize,
        id: "69b2911d0d8dfb3d",
        pattern: "(AHUAbgBBAHQATABvAGEAZA|dW5BdExvYW|IAdQBuAEEAdABMAG8AYQBkA|J1bkF0TG9hZ|UgB1AG4AQQB0AEwAbwBhAGQA|UnVuQXRMb2Fk)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_pyagent_persistence.yar",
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
        index: 1794usize,
        id: "6c2d8c47d4e8164f",
        pattern: "(AAQQBZAEwATwBBAEQAXwBCAEEAUwBFADYANA|AEEAWQBMAE8AQQBEAF8AQgBBAFMARQA2ADQA|BBWUxPQURfQkFTRTY0|QVlMT0FEX0JBU0U2N|UABBAFkATABPAEEARABfAEIAQQBTAEUANgA0A|UEFZTE9BRF9CQVNFNj)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_malware_MacOS_plist_suspicious.yar",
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
        index: 3070usize,
        id: "76cd424fa06b83e5",
        pattern: "(hiptop|avantgo|plucker|xiino|blazer|elaine)",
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
        index: 1797usize,
        id: "9068a73115d23777",
        pattern: "(AG8AYwBrAGUAdAAuAFMATwBDAEsAXwBTAFQAUgBFAEEATQ|b2NrZXQuU09DS19TVFJFQU|c29ja2V0LlNPQ0tfU1RSRUFN|cwBvAGMAawBlAHQALgBTAE8AQwBLAF8AUwBUAFIARQBBAE0A|MAbwBjAGsAZQB0AC4AUwBPAEMASwBfAFMAVABSAEUAQQBNA|NvY2tldC5TT0NLX1NUUkVBT)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_python_reverse_shell.yara",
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
        index: 757usize,
        id: "9deb0aa9ece47d9b",
        pattern: "(4AcgBlAGMAdg|5yZWN2|AHIAZQBjAHYA|cmVjd|LgByAGUAYwB2A|LnJlY3)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_python_reverse_shell.yara",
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
        index: 1804usize,
        id: "b085e6a32684e98c",
        pattern: "(AHUAYgBwAHIAbwBjAGUAcwBzA|c3VicHJvY2Vzc|cwB1AGIAcAByAG8AYwBlAHMAcw|dWJwcm9jZXNz|MAdQBiAHAAcgBvAGMAZQBzAHMA|N1YnByb2Nlc3)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_malware_MacOS_plist_suspicious.yar",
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
        index: 1795usize,
        id: "c330e331acea13c3",
        pattern: "(AAcgBvAGcAcgBhAG0AQQByAGcAdQBtAGUAbgB0AHMA|AHIAbwBnAHIAYQBtAEEAcgBnAHUAbQBlAG4AdABzA|Byb2dyYW1Bcmd1bWVudH|cm9ncmFtQXJndW1lbnRz|UAByAG8AZwByAGEAbQBBAHIAZwB1AG0AZQBuAHQAcw|UHJvZ3JhbUFyZ3VtZW50c)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_pyagent_persistence.yar",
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
        index: 1799usize,
        id: "df2f53fc1447df84",
        pattern: "(AGUAdABfAGwAYQB1AG4AYwBoAF8AYQBnAGUAbgB0AF8AZABpAHIAZQBjAHQAbwByAHkA|cAZQB0AF8AbABhAHUAbgBjAGgAXwBhAGcAZQBuAHQAXwBkAGkAcgBlAGMAdABvAHIAeQ|dldF9sYXVuY2hfYWdlbnRfZGlyZWN0b3J5|Z2V0X2xhdW5jaF9hZ2VudF9kaXJlY3Rvcn|ZwBlAHQAXwBsAGEAdQBuAGMAaABfAGEAZwBlAG4AdABfAGQAaQByAGUAYwB0AG8AcgB5A|ZXRfbGF1bmNoX2FnZW50X2RpcmVjdG9ye)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_evilosx.yar",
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
        index: 3114usize,
        id: "eb182fda1c0d8dc3",
        pattern: "(javascript|jscript|ecmascript|xml|html|text/)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_output.php",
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
        index: 1806usize,
        id: "fa9fc0ceccdefbfe",
        pattern: "(AHYAaQBsAE8AUwBYA|dmlsT1NY|RQB2AGkAbABPAFMAWA|RXZpbE9TW|UAdgBpAGwATwBTAFgA|V2aWxPU1)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_osx_evilosx.yar",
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
        index: 2100usize,
        id: "e8d12413bc2e7260",
        pattern: "(Player FM|Pocket Casts|DoggCatcher|Spotify|MediaMonkey|MediaGo|BashPodder)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3249usize,
        id: "db6cb829f6494069",
        pattern: "(zip|tar|tar\\.gz|tgz|gz|tar\\.bz2|tbz|tbz2|tb2|bz2)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/path_regex.rb",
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
        index: 2322usize,
        id: "30d9d9a5f8f5f602",
        pattern: "([0-9\\.]+)(k|m|g|b|kb|mb|gb)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/search.php",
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
        index: 583usize,
        id: "3da00246ce4b44e9",
        pattern: "(([0-9]:)?)(([0-5][0-9]|[0-9])?):[0-5][0-9]",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/comment.rb",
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
        index: 1979usize,
        id: "a94ef837d43e3a0a",
        pattern: "(HomePod)(?:;| Simulator;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3084usize,
        id: "aafddf29af641877",
        pattern: "(iPhone)(?:;| Simulator;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1830usize,
        id: "cdec0ca93ea00ab3",
        pattern: "(Apple Watch)(?:;| Simulator;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3083usize,
        id: "fc47273fd661719e",
        pattern: "(iPad)(?:;| Simulator;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3088usize,
        id: "09ab1a9f6bc36d28",
        pattern: "(iPod)(?:;| touch;| Simulator;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 605usize,
        id: "98b462834232aa1c",
        pattern: "((downloads|\\.dl)\\.|//)sourceforge",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
    fn setup_rust_f44f889bff58af9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F44F889BFF58AF9B,
        GROUP_NAME,
        "count_rust_bash_zsh_fish_pwsh_f44f889bff58af9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f44f889bff58af9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f44f889bff58af9b)]
    fn rust_f44f889bff58af9b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f44f889bff58af9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f44f889bff58af9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F44F889BFF58AF9B,
        GROUP_NAME,
        "count_rust_bash_zsh_fish_pwsh_f44f889bff58af9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f44f889bff58af9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f44f889bff58af9b)]
    fn reference_f44f889bff58af9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f44f889bff58af9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7af45fe731d27318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7AF45FE731D27318,
        GROUP_NAME,
        "count_pcre_feed_rss_rdf_atom_7af45fe731d27318"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7af45fe731d27318)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7af45fe731d27318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7af45fe731d27318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7af45fe731d27318)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7af45fe731d27318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7af45fe731d27318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7af45fe731d27318)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7af45fe731d27318)]
    #[bench::space_run(args = (8usize), setup = setup_native_7af45fe731d27318)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7af45fe731d27318)]
    #[bench::alternating(args = (10usize), setup = setup_native_7af45fe731d27318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7af45fe731d27318)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7af45fe731d27318)]
    fn native_7af45fe731d27318(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7af45fe731d27318"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7af45fe731d27318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AF45FE731D27318,
        GROUP_NAME,
        "count_rust_feed_rss_rdf_atom_7af45fe731d27318"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7af45fe731d27318)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7af45fe731d27318)]
    fn rust_7af45fe731d27318(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7af45fe731d27318"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7af45fe731d27318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AF45FE731D27318,
        GROUP_NAME,
        "count_rust_feed_rss_rdf_atom_7af45fe731d27318"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7af45fe731d27318)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7af45fe731d27318)]
    fn reference_7af45fe731d27318(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7af45fe731d27318"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8807a388e096dd83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8807A388E096DD83,
        GROUP_NAME,
        "count_pcre_powershell_cmd_python_bash_8807a388e096dd83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8807a388e096dd83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8807a388e096dd83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8807a388e096dd83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8807a388e096dd83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8807a388e096dd83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8807a388e096dd83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8807a388e096dd83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8807a388e096dd83)]
    #[bench::space_run(args = (8usize), setup = setup_native_8807a388e096dd83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8807a388e096dd83)]
    #[bench::alternating(args = (10usize), setup = setup_native_8807a388e096dd83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8807a388e096dd83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8807a388e096dd83)]
    fn native_8807a388e096dd83(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8807a388e096dd83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8807a388e096dd83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8807A388E096DD83,
        GROUP_NAME,
        "count_rust_powershell_cmd_python_bash_8807a388e096dd83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8807a388e096dd83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8807a388e096dd83)]
    fn rust_8807a388e096dd83(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8807a388e096dd83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8807a388e096dd83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8807A388E096DD83,
        GROUP_NAME,
        "count_rust_powershell_cmd_python_bash_8807a388e096dd83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8807a388e096dd83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8807a388e096dd83)]
    fn reference_8807a388e096dd83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8807a388e096dd83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb0487e85e8a8915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB0487E85E8A8915,
        GROUP_NAME,
        "count_pcre_windows_android_wetab_maemo_fb0487e85e8a8915"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb0487e85e8a8915)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb0487e85e8a8915)]
    fn native_fb0487e85e8a8915(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb0487e85e8a8915"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb0487e85e8a8915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB0487E85E8A8915,
        GROUP_NAME,
        "count_rust_windows_android_wetab_maemo_fb0487e85e8a8915"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb0487e85e8a8915)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb0487e85e8a8915)]
    fn rust_fb0487e85e8a8915(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb0487e85e8a8915"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb0487e85e8a8915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB0487E85E8A8915,
        GROUP_NAME,
        "count_rust_windows_android_wetab_maemo_fb0487e85e8a8915"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb0487e85e8a8915)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb0487e85e8a8915)]
    fn reference_fb0487e85e8a8915(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb0487e85e8a8915"
        );
        std::hint::black_box(result)
    }
    fn setup_native_122d4b21338adbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_122D4B21338ADBDF,
        GROUP_NAME,
        "count_pcre_agkabqblac4acwbsaguazqbwa_aw_122d4b21338adbdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_122d4b21338adbdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_122d4b21338adbdf)]
    fn native_122d4b21338adbdf(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_122d4b21338adbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_122d4b21338adbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_122D4B21338ADBDF,
        GROUP_NAME,
        "count_rust_agkabqblac4acwbsaguazqbwa_aw_122d4b21338adbdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_122d4b21338adbdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_122d4b21338adbdf)]
    fn rust_122d4b21338adbdf(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_122d4b21338adbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_122d4b21338adbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_122D4B21338ADBDF,
        GROUP_NAME,
        "count_rust_agkabqblac4acwbsaguazqbwa_aw_122d4b21338adbdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_122d4b21338adbdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_122d4b21338adbdf)]
    fn reference_122d4b21338adbdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_122d4b21338adbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2304462f31775485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2304462F31775485,
        GROUP_NAME,
        "count_pcre_agqazabfaggazqbhagqazqbya_ea_2304462f31775485"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2304462f31775485)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2304462f31775485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2304462f31775485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2304462f31775485)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2304462f31775485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2304462f31775485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2304462f31775485)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2304462f31775485)]
    #[bench::space_run(args = (8usize), setup = setup_native_2304462f31775485)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2304462f31775485)]
    #[bench::alternating(args = (10usize), setup = setup_native_2304462f31775485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2304462f31775485)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2304462f31775485)]
    fn native_2304462f31775485(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2304462f31775485"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2304462f31775485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2304462F31775485,
        GROUP_NAME,
        "count_rust_agqazabfaggazqbhagqazqbya_ea_2304462f31775485"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2304462f31775485)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2304462f31775485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2304462f31775485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2304462f31775485)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2304462f31775485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2304462f31775485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2304462f31775485)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2304462f31775485)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2304462f31775485)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2304462f31775485)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2304462f31775485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2304462f31775485)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2304462f31775485)]
    fn rust_2304462f31775485(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2304462f31775485"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2304462f31775485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2304462F31775485,
        GROUP_NAME,
        "count_rust_agqazabfaggazqbhagqazqbya_ea_2304462f31775485"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2304462f31775485)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2304462f31775485)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2304462f31775485)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2304462f31775485)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2304462f31775485)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2304462f31775485)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2304462f31775485)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2304462f31775485)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2304462f31775485)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2304462f31775485)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2304462f31775485)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2304462f31775485)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2304462f31775485)]
    fn reference_2304462f31775485(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2304462f31775485"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27f087ab4cc653fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27F087AB4CC653FB,
        GROUP_NAME,
        "count_pcre_ahaababpahmada_cgxpc3_pabwag_27f087ab4cc653fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27f087ab4cc653fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27f087ab4cc653fb)]
    fn native_27f087ab4cc653fb(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27f087ab4cc653fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27f087ab4cc653fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27F087AB4CC653FB,
        GROUP_NAME,
        "count_rust_ahaababpahmada_cgxpc3_pabwag_27f087ab4cc653fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27f087ab4cc653fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27f087ab4cc653fb)]
    fn rust_27f087ab4cc653fb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27f087ab4cc653fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27f087ab4cc653fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27F087AB4CC653FB,
        GROUP_NAME,
        "count_rust_ahaababpahmada_cgxpc3_pabwag_27f087ab4cc653fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27f087ab4cc653fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27f087ab4cc653fb)]
    fn reference_27f087ab4cc653fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27f087ab4cc653fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e157c11d23f5f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E157C11D23F5F52,
        GROUP_NAME,
        "count_pcre_agkaygbyageacgb5a_awjyyxj5_t_2e157c11d23f5f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e157c11d23f5f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e157c11d23f5f52)]
    fn native_2e157c11d23f5f52(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e157c11d23f5f52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e157c11d23f5f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E157C11D23F5F52,
        GROUP_NAME,
        "count_rust_agkaygbyageacgb5a_awjyyxj5_t_2e157c11d23f5f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e157c11d23f5f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e157c11d23f5f52)]
    fn rust_2e157c11d23f5f52(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e157c11d23f5f52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e157c11d23f5f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E157C11D23F5F52,
        GROUP_NAME,
        "count_rust_agkaygbyageacgb5a_awjyyxj5_t_2e157c11d23f5f52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e157c11d23f5f52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e157c11d23f5f52)]
    fn reference_2e157c11d23f5f52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e157c11d23f5f52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_351eae1329632279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_351EAE1329632279, GROUP_NAME, "count_pcre_mod_351eae1329632279")]
    #[bench::empty(args = (0usize), setup = setup_native_351eae1329632279)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_351eae1329632279)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_351eae1329632279)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_351eae1329632279)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_351eae1329632279)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_351eae1329632279)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_351eae1329632279)]
    #[bench::zero_run(args = (7usize), setup = setup_native_351eae1329632279)]
    #[bench::space_run(args = (8usize), setup = setup_native_351eae1329632279)]
    #[bench::newline_run(args = (9usize), setup = setup_native_351eae1329632279)]
    #[bench::alternating(args = (10usize), setup = setup_native_351eae1329632279)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_351eae1329632279)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_351eae1329632279)]
    fn native_351eae1329632279(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_351eae1329632279"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_351eae1329632279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_351EAE1329632279, GROUP_NAME, "count_rust_mod_351eae1329632279")]
    #[bench::empty(args = (0usize), setup = setup_rust_351eae1329632279)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_351eae1329632279)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_351eae1329632279)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_351eae1329632279)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_351eae1329632279)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_351eae1329632279)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_351eae1329632279)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_351eae1329632279)]
    #[bench::space_run(args = (8usize), setup = setup_rust_351eae1329632279)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_351eae1329632279)]
    #[bench::alternating(args = (10usize), setup = setup_rust_351eae1329632279)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_351eae1329632279)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_351eae1329632279)]
    fn rust_351eae1329632279(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_351eae1329632279"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_351eae1329632279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_351EAE1329632279,
        GROUP_NAME,
        "count_rust_mod_351eae1329632279"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_351eae1329632279)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_351eae1329632279)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_351eae1329632279)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_351eae1329632279)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_351eae1329632279)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_351eae1329632279)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_351eae1329632279)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_351eae1329632279)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_351eae1329632279)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_351eae1329632279)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_351eae1329632279)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_351eae1329632279)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_351eae1329632279)]
    fn reference_351eae1329632279(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_351eae1329632279"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59009251dc1cd069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59009251DC1CD069,
        GROUP_NAME,
        "count_pcre_cookie_key_token_password_59009251dc1cd069"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59009251dc1cd069)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59009251dc1cd069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59009251dc1cd069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59009251dc1cd069)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59009251dc1cd069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59009251dc1cd069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59009251dc1cd069)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59009251dc1cd069)]
    #[bench::space_run(args = (8usize), setup = setup_native_59009251dc1cd069)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59009251dc1cd069)]
    #[bench::alternating(args = (10usize), setup = setup_native_59009251dc1cd069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59009251dc1cd069)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59009251dc1cd069)]
    fn native_59009251dc1cd069(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59009251dc1cd069"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59009251dc1cd069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59009251DC1CD069,
        GROUP_NAME,
        "count_rust_cookie_key_token_password_59009251dc1cd069"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59009251dc1cd069)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59009251dc1cd069)]
    fn rust_59009251dc1cd069(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59009251dc1cd069"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59009251dc1cd069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59009251DC1CD069,
        GROUP_NAME,
        "count_rust_cookie_key_token_password_59009251dc1cd069"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59009251dc1cd069)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59009251dc1cd069)]
    fn reference_59009251dc1cd069(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59009251dc1cd069"
        );
        std::hint::black_box(result)
    }
    fn setup_native_655c0cc9a8cddf41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_655C0CC9A8CDDF41,
        GROUP_NAME,
        "count_pcre_ahqayqbyahqasqbuahqazqbyahya_655c0cc9a8cddf41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::space_run(args = (8usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::alternating(args = (10usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_655c0cc9a8cddf41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_655c0cc9a8cddf41)]
    fn native_655c0cc9a8cddf41(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_655c0cc9a8cddf41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_655c0cc9a8cddf41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_655C0CC9A8CDDF41,
        GROUP_NAME,
        "count_rust_ahqayqbyahqasqbuahqazqbyahya_655c0cc9a8cddf41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_655c0cc9a8cddf41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_655c0cc9a8cddf41)]
    fn rust_655c0cc9a8cddf41(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_655c0cc9a8cddf41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_655c0cc9a8cddf41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_655C0CC9A8CDDF41,
        GROUP_NAME,
        "count_rust_ahqayqbyahqasqbuahqazqbyahya_655c0cc9a8cddf41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_655c0cc9a8cddf41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_655c0cc9a8cddf41)]
    fn reference_655c0cc9a8cddf41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_655c0cc9a8cddf41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_665e561e79bc20b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_665E561E79BC20B7,
        GROUP_NAME,
        "count_pcre_4aywbvag4abgblagmadaaoacga_5_665e561e79bc20b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_665e561e79bc20b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_665e561e79bc20b7)]
    fn native_665e561e79bc20b7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_665e561e79bc20b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_665e561e79bc20b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_665E561E79BC20B7,
        GROUP_NAME,
        "count_rust_4aywbvag4abgblagmadaaoacga_5_665e561e79bc20b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_665e561e79bc20b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_665e561e79bc20b7)]
    fn rust_665e561e79bc20b7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_665e561e79bc20b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_665e561e79bc20b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_665E561E79BC20B7,
        GROUP_NAME,
        "count_rust_4aywbvag4abgblagmadaaoacga_5_665e561e79bc20b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_665e561e79bc20b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_665e561e79bc20b7)]
    fn reference_665e561e79bc20b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_665e561e79bc20b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69b2911d0d8dfb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69B2911D0D8DFB3D,
        GROUP_NAME,
        "count_pcre_ahuabgbbahqatabvageaza_dw5bd_69b2911d0d8dfb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69b2911d0d8dfb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69b2911d0d8dfb3d)]
    fn native_69b2911d0d8dfb3d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69b2911d0d8dfb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69b2911d0d8dfb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69B2911D0D8DFB3D,
        GROUP_NAME,
        "count_rust_ahuabgbbahqatabvageaza_dw5bd_69b2911d0d8dfb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69b2911d0d8dfb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69b2911d0d8dfb3d)]
    fn rust_69b2911d0d8dfb3d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69b2911d0d8dfb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69b2911d0d8dfb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69B2911D0D8DFB3D,
        GROUP_NAME,
        "count_rust_ahuabgbbahqatabvageaza_dw5bd_69b2911d0d8dfb3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69b2911d0d8dfb3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69b2911d0d8dfb3d)]
    fn reference_69b2911d0d8dfb3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69b2911d0d8dfb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c2d8c47d4e8164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C2D8C47D4E8164F,
        GROUP_NAME,
        "count_pcre_aaqqbzaewatwbbaeqaxwbcaeeauw_6c2d8c47d4e8164f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c2d8c47d4e8164f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c2d8c47d4e8164f)]
    fn native_6c2d8c47d4e8164f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c2d8c47d4e8164f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c2d8c47d4e8164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C2D8C47D4E8164F,
        GROUP_NAME,
        "count_rust_aaqqbzaewatwbbaeqaxwbcaeeauw_6c2d8c47d4e8164f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c2d8c47d4e8164f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c2d8c47d4e8164f)]
    fn rust_6c2d8c47d4e8164f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c2d8c47d4e8164f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c2d8c47d4e8164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C2D8C47D4E8164F,
        GROUP_NAME,
        "count_rust_aaqqbzaewatwbbaeqaxwbcaeeauw_6c2d8c47d4e8164f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c2d8c47d4e8164f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c2d8c47d4e8164f)]
    fn reference_6c2d8c47d4e8164f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c2d8c47d4e8164f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76cd424fa06b83e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76CD424FA06B83E5,
        GROUP_NAME,
        "count_rust_hiptop_avantgo_plucker_xiino_76cd424fa06b83e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76cd424fa06b83e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76cd424fa06b83e5)]
    fn rust_76cd424fa06b83e5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76cd424fa06b83e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76cd424fa06b83e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76CD424FA06B83E5,
        GROUP_NAME,
        "count_rust_hiptop_avantgo_plucker_xiino_76cd424fa06b83e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76cd424fa06b83e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76cd424fa06b83e5)]
    fn reference_76cd424fa06b83e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76cd424fa06b83e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9068a73115d23777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9068A73115D23777,
        GROUP_NAME,
        "count_pcre_ag8aywbraguadaauafmatwbdaesa_9068a73115d23777"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9068a73115d23777)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9068a73115d23777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9068a73115d23777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9068a73115d23777)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9068a73115d23777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9068a73115d23777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9068a73115d23777)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9068a73115d23777)]
    #[bench::space_run(args = (8usize), setup = setup_native_9068a73115d23777)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9068a73115d23777)]
    #[bench::alternating(args = (10usize), setup = setup_native_9068a73115d23777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9068a73115d23777)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9068a73115d23777)]
    fn native_9068a73115d23777(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9068a73115d23777"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9068a73115d23777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9068A73115D23777,
        GROUP_NAME,
        "count_rust_ag8aywbraguadaauafmatwbdaesa_9068a73115d23777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9068a73115d23777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9068a73115d23777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9068a73115d23777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9068a73115d23777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9068a73115d23777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9068a73115d23777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9068a73115d23777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9068a73115d23777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9068a73115d23777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9068a73115d23777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9068a73115d23777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9068a73115d23777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9068a73115d23777)]
    fn rust_9068a73115d23777(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9068a73115d23777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9068a73115d23777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9068A73115D23777,
        GROUP_NAME,
        "count_rust_ag8aywbraguadaauafmatwbdaesa_9068a73115d23777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9068a73115d23777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9068a73115d23777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9068a73115d23777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9068a73115d23777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9068a73115d23777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9068a73115d23777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9068a73115d23777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9068a73115d23777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9068a73115d23777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9068a73115d23777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9068a73115d23777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9068a73115d23777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9068a73115d23777)]
    fn reference_9068a73115d23777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9068a73115d23777"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9deb0aa9ece47d9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DEB0AA9ECE47D9B,
        GROUP_NAME,
        "count_pcre_4acgblagmadg_5yzwn2_ahiazqbj_9deb0aa9ece47d9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9deb0aa9ece47d9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9deb0aa9ece47d9b)]
    fn native_9deb0aa9ece47d9b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9deb0aa9ece47d9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9deb0aa9ece47d9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DEB0AA9ECE47D9B,
        GROUP_NAME,
        "count_rust_4acgblagmadg_5yzwn2_ahiazqbj_9deb0aa9ece47d9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9deb0aa9ece47d9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9deb0aa9ece47d9b)]
    fn rust_9deb0aa9ece47d9b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9deb0aa9ece47d9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9deb0aa9ece47d9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DEB0AA9ECE47D9B,
        GROUP_NAME,
        "count_rust_4acgblagmadg_5yzwn2_ahiazqbj_9deb0aa9ece47d9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9deb0aa9ece47d9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9deb0aa9ece47d9b)]
    fn reference_9deb0aa9ece47d9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9deb0aa9ece47d9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b085e6a32684e98c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B085E6A32684E98C,
        GROUP_NAME,
        "count_pcre_ahuaygbwahiabwbjaguacwbza_c3_b085e6a32684e98c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b085e6a32684e98c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b085e6a32684e98c)]
    fn native_b085e6a32684e98c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b085e6a32684e98c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b085e6a32684e98c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B085E6A32684E98C,
        GROUP_NAME,
        "count_rust_ahuaygbwahiabwbjaguacwbza_c3_b085e6a32684e98c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b085e6a32684e98c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b085e6a32684e98c)]
    fn rust_b085e6a32684e98c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b085e6a32684e98c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b085e6a32684e98c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B085E6A32684E98C,
        GROUP_NAME,
        "count_rust_ahuaygbwahiabwbjaguacwbza_c3_b085e6a32684e98c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b085e6a32684e98c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b085e6a32684e98c)]
    fn reference_b085e6a32684e98c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b085e6a32684e98c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c330e331acea13c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C330E331ACEA13C3,
        GROUP_NAME,
        "count_pcre_aacgbvagcacgbhag0aqqbyagcadq_c330e331acea13c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c330e331acea13c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c330e331acea13c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c330e331acea13c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c330e331acea13c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c330e331acea13c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c330e331acea13c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c330e331acea13c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c330e331acea13c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c330e331acea13c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c330e331acea13c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c330e331acea13c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c330e331acea13c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c330e331acea13c3)]
    fn native_c330e331acea13c3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c330e331acea13c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c330e331acea13c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C330E331ACEA13C3,
        GROUP_NAME,
        "count_rust_aacgbvagcacgbhag0aqqbyagcadq_c330e331acea13c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c330e331acea13c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c330e331acea13c3)]
    fn rust_c330e331acea13c3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c330e331acea13c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c330e331acea13c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C330E331ACEA13C3,
        GROUP_NAME,
        "count_rust_aacgbvagcacgbhag0aqqbyagcadq_c330e331acea13c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c330e331acea13c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c330e331acea13c3)]
    fn reference_c330e331acea13c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c330e331acea13c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df2f53fc1447df84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF2F53FC1447DF84,
        GROUP_NAME,
        "count_pcre_aguadabfagwayqb1ag4aywboaf8a_df2f53fc1447df84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::space_run(args = (8usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::alternating(args = (10usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df2f53fc1447df84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df2f53fc1447df84)]
    fn native_df2f53fc1447df84(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df2f53fc1447df84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df2f53fc1447df84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF2F53FC1447DF84,
        GROUP_NAME,
        "count_rust_aguadabfagwayqb1ag4aywboaf8a_df2f53fc1447df84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df2f53fc1447df84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df2f53fc1447df84)]
    fn rust_df2f53fc1447df84(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df2f53fc1447df84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df2f53fc1447df84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF2F53FC1447DF84,
        GROUP_NAME,
        "count_rust_aguadabfagwayqb1ag4aywboaf8a_df2f53fc1447df84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df2f53fc1447df84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df2f53fc1447df84)]
    fn reference_df2f53fc1447df84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df2f53fc1447df84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb182fda1c0d8dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB182FDA1C0D8DC3,
        GROUP_NAME,
        "count_pcre_javascript_jscript_ecmascrip_eb182fda1c0d8dc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb182fda1c0d8dc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb182fda1c0d8dc3)]
    fn native_eb182fda1c0d8dc3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb182fda1c0d8dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb182fda1c0d8dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB182FDA1C0D8DC3,
        GROUP_NAME,
        "count_rust_javascript_jscript_ecmascrip_eb182fda1c0d8dc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb182fda1c0d8dc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb182fda1c0d8dc3)]
    fn rust_eb182fda1c0d8dc3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb182fda1c0d8dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb182fda1c0d8dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB182FDA1C0D8DC3,
        GROUP_NAME,
        "count_rust_javascript_jscript_ecmascrip_eb182fda1c0d8dc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb182fda1c0d8dc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb182fda1c0d8dc3)]
    fn reference_eb182fda1c0d8dc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb182fda1c0d8dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa9fc0ceccdefbfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA9FC0CECCDEFBFE,
        GROUP_NAME,
        "count_pcre_ahyaaqbsae8auwbya_dmlst1ny_r_fa9fc0ceccdefbfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa9fc0ceccdefbfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa9fc0ceccdefbfe)]
    fn native_fa9fc0ceccdefbfe(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa9fc0ceccdefbfe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa9fc0ceccdefbfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA9FC0CECCDEFBFE,
        GROUP_NAME,
        "count_rust_ahyaaqbsae8auwbya_dmlst1ny_r_fa9fc0ceccdefbfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa9fc0ceccdefbfe)]
    fn rust_fa9fc0ceccdefbfe(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa9fc0ceccdefbfe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa9fc0ceccdefbfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA9FC0CECCDEFBFE,
        GROUP_NAME,
        "count_rust_ahyaaqbsae8auwbya_dmlst1ny_r_fa9fc0ceccdefbfe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa9fc0ceccdefbfe)]
    fn reference_fa9fc0ceccdefbfe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa9fc0ceccdefbfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8d12413bc2e7260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8D12413BC2E7260,
        GROUP_NAME,
        "count_pcre_player_fm_pocket_casts_e8d12413bc2e7260"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8d12413bc2e7260)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8d12413bc2e7260)]
    fn native_e8d12413bc2e7260(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8d12413bc2e7260"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8d12413bc2e7260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8D12413BC2E7260,
        GROUP_NAME,
        "count_rust_player_fm_pocket_casts_e8d12413bc2e7260"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8d12413bc2e7260)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8d12413bc2e7260)]
    fn rust_e8d12413bc2e7260(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8d12413bc2e7260"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8d12413bc2e7260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8D12413BC2E7260,
        GROUP_NAME,
        "count_rust_player_fm_pocket_casts_e8d12413bc2e7260"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8d12413bc2e7260)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8d12413bc2e7260)]
    fn reference_e8d12413bc2e7260(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8d12413bc2e7260"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db6cb829f6494069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB6CB829F6494069,
        GROUP_NAME,
        "count_pcre_zip_tar_tar_gz_db6cb829f6494069"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db6cb829f6494069)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db6cb829f6494069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db6cb829f6494069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db6cb829f6494069)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db6cb829f6494069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db6cb829f6494069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db6cb829f6494069)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db6cb829f6494069)]
    #[bench::space_run(args = (8usize), setup = setup_native_db6cb829f6494069)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db6cb829f6494069)]
    #[bench::alternating(args = (10usize), setup = setup_native_db6cb829f6494069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db6cb829f6494069)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db6cb829f6494069)]
    fn native_db6cb829f6494069(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db6cb829f6494069"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db6cb829f6494069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB6CB829F6494069,
        GROUP_NAME,
        "count_rust_zip_tar_tar_gz_db6cb829f6494069"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db6cb829f6494069)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db6cb829f6494069)]
    fn rust_db6cb829f6494069(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db6cb829f6494069"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db6cb829f6494069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB6CB829F6494069,
        GROUP_NAME,
        "count_rust_zip_tar_tar_gz_db6cb829f6494069"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db6cb829f6494069)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db6cb829f6494069)]
    fn reference_db6cb829f6494069(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db6cb829f6494069"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30d9d9a5f8f5f602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30D9D9A5F8F5F602,
        GROUP_NAME,
        "count_pcre_0_9_k_m_30d9d9a5f8f5f602"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::space_run(args = (8usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::alternating(args = (10usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30d9d9a5f8f5f602)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30d9d9a5f8f5f602)]
    fn native_30d9d9a5f8f5f602(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30d9d9a5f8f5f602"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30d9d9a5f8f5f602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30D9D9A5F8F5F602,
        GROUP_NAME,
        "count_rust_0_9_k_m_30d9d9a5f8f5f602"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30d9d9a5f8f5f602)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30d9d9a5f8f5f602)]
    fn rust_30d9d9a5f8f5f602(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30d9d9a5f8f5f602"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30d9d9a5f8f5f602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30D9D9A5F8F5F602,
        GROUP_NAME,
        "count_rust_0_9_k_m_30d9d9a5f8f5f602"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30d9d9a5f8f5f602)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30d9d9a5f8f5f602)]
    fn reference_30d9d9a5f8f5f602(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30d9d9a5f8f5f602"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3da00246ce4b44e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DA00246CE4B44E9,
        GROUP_NAME,
        "count_pcre_0_9_0_5_3da00246ce4b44e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3da00246ce4b44e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3da00246ce4b44e9)]
    fn native_3da00246ce4b44e9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3da00246ce4b44e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3da00246ce4b44e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DA00246CE4B44E9,
        GROUP_NAME,
        "count_rust_0_9_0_5_3da00246ce4b44e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3da00246ce4b44e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3da00246ce4b44e9)]
    fn rust_3da00246ce4b44e9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3da00246ce4b44e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3da00246ce4b44e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DA00246CE4B44E9,
        GROUP_NAME,
        "count_rust_0_9_0_5_3da00246ce4b44e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3da00246ce4b44e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3da00246ce4b44e9)]
    fn reference_3da00246ce4b44e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3da00246ce4b44e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a94ef837d43e3a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A94EF837D43E3A0A,
        GROUP_NAME,
        "count_rust_homepod_simulator_a94ef837d43e3a0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a94ef837d43e3a0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a94ef837d43e3a0a)]
    fn rust_a94ef837d43e3a0a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a94ef837d43e3a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a94ef837d43e3a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A94EF837D43E3A0A,
        GROUP_NAME,
        "count_rust_homepod_simulator_a94ef837d43e3a0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a94ef837d43e3a0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a94ef837d43e3a0a)]
    fn reference_a94ef837d43e3a0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a94ef837d43e3a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aafddf29af641877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAFDDF29AF641877,
        GROUP_NAME,
        "count_rust_iphone_simulator_aafddf29af641877"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aafddf29af641877)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aafddf29af641877)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aafddf29af641877)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aafddf29af641877)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aafddf29af641877)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aafddf29af641877)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aafddf29af641877)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aafddf29af641877)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aafddf29af641877)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aafddf29af641877)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aafddf29af641877)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aafddf29af641877)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aafddf29af641877)]
    fn rust_aafddf29af641877(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aafddf29af641877"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aafddf29af641877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAFDDF29AF641877,
        GROUP_NAME,
        "count_rust_iphone_simulator_aafddf29af641877"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aafddf29af641877)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aafddf29af641877)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aafddf29af641877)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aafddf29af641877)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aafddf29af641877)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aafddf29af641877)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aafddf29af641877)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aafddf29af641877)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aafddf29af641877)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aafddf29af641877)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aafddf29af641877)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aafddf29af641877)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aafddf29af641877)]
    fn reference_aafddf29af641877(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aafddf29af641877"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdec0ca93ea00ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDEC0CA93EA00AB3,
        GROUP_NAME,
        "count_rust_apple_watch_simulator_cdec0ca93ea00ab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdec0ca93ea00ab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdec0ca93ea00ab3)]
    fn rust_cdec0ca93ea00ab3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdec0ca93ea00ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdec0ca93ea00ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDEC0CA93EA00AB3,
        GROUP_NAME,
        "count_rust_apple_watch_simulator_cdec0ca93ea00ab3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdec0ca93ea00ab3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdec0ca93ea00ab3)]
    fn reference_cdec0ca93ea00ab3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdec0ca93ea00ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc47273fd661719e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC47273FD661719E,
        GROUP_NAME,
        "count_rust_ipad_simulator_fc47273fd661719e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc47273fd661719e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc47273fd661719e)]
    fn rust_fc47273fd661719e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc47273fd661719e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc47273fd661719e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC47273FD661719E,
        GROUP_NAME,
        "count_rust_ipad_simulator_fc47273fd661719e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc47273fd661719e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc47273fd661719e)]
    fn reference_fc47273fd661719e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc47273fd661719e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09ab1a9f6bc36d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09AB1A9F6BC36D28,
        GROUP_NAME,
        "count_rust_ipod_touch_simulator_09ab1a9f6bc36d28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09ab1a9f6bc36d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09ab1a9f6bc36d28)]
    fn rust_09ab1a9f6bc36d28(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09ab1a9f6bc36d28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09ab1a9f6bc36d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09AB1A9F6BC36D28,
        GROUP_NAME,
        "count_rust_ipod_touch_simulator_09ab1a9f6bc36d28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09ab1a9f6bc36d28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09ab1a9f6bc36d28)]
    fn reference_09ab1a9f6bc36d28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09ab1a9f6bc36d28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98b462834232aa1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98B462834232AA1C,
        GROUP_NAME,
        "count_pcre_downloads_dl_sourceforge_98b462834232aa1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98b462834232aa1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98b462834232aa1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98b462834232aa1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98b462834232aa1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98b462834232aa1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98b462834232aa1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98b462834232aa1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98b462834232aa1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_98b462834232aa1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98b462834232aa1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_98b462834232aa1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98b462834232aa1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98b462834232aa1c)]
    fn native_98b462834232aa1c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98b462834232aa1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98b462834232aa1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98B462834232AA1C,
        GROUP_NAME,
        "count_rust_downloads_dl_sourceforge_98b462834232aa1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98b462834232aa1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98b462834232aa1c)]
    fn rust_98b462834232aa1c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98b462834232aa1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98b462834232aa1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98B462834232AA1C,
        GROUP_NAME,
        "count_rust_downloads_dl_sourceforge_98b462834232aa1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98b462834232aa1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98b462834232aa1c)]
    fn reference_98b462834232aa1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98b462834232aa1c"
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
                criterion::BenchmarkId::new(RUST_F44F889BFF58AF9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f44f889bff58af9b(regime);
                    bencher.iter(|| rust_f44f889bff58af9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F44F889BFF58AF9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f44f889bff58af9b(regime);
                    bencher.iter(|| reference_f44f889bff58af9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AF45FE731D27318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7af45fe731d27318(regime);
                    bencher.iter(|| native_7af45fe731d27318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AF45FE731D27318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7af45fe731d27318(regime);
                    bencher.iter(|| rust_7af45fe731d27318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AF45FE731D27318.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7af45fe731d27318(regime);
                    bencher.iter(|| reference_7af45fe731d27318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8807A388E096DD83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8807a388e096dd83(regime);
                    bencher.iter(|| native_8807a388e096dd83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8807A388E096DD83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8807a388e096dd83(regime);
                    bencher.iter(|| rust_8807a388e096dd83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8807A388E096DD83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8807a388e096dd83(regime);
                    bencher.iter(|| reference_8807a388e096dd83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB0487E85E8A8915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb0487e85e8a8915(regime);
                    bencher.iter(|| native_fb0487e85e8a8915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB0487E85E8A8915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb0487e85e8a8915(regime);
                    bencher.iter(|| rust_fb0487e85e8a8915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB0487E85E8A8915.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb0487e85e8a8915(regime);
                    bencher.iter(|| reference_fb0487e85e8a8915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_122D4B21338ADBDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_122d4b21338adbdf(regime);
                    bencher.iter(|| native_122d4b21338adbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_122D4B21338ADBDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_122d4b21338adbdf(regime);
                    bencher.iter(|| rust_122d4b21338adbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_122D4B21338ADBDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_122d4b21338adbdf(regime);
                    bencher.iter(|| reference_122d4b21338adbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2304462F31775485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2304462f31775485(regime);
                    bencher.iter(|| native_2304462f31775485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2304462F31775485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2304462f31775485(regime);
                    bencher.iter(|| rust_2304462f31775485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2304462F31775485.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2304462f31775485(regime);
                    bencher.iter(|| reference_2304462f31775485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27F087AB4CC653FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27f087ab4cc653fb(regime);
                    bencher.iter(|| native_27f087ab4cc653fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27F087AB4CC653FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27f087ab4cc653fb(regime);
                    bencher.iter(|| rust_27f087ab4cc653fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27F087AB4CC653FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27f087ab4cc653fb(regime);
                    bencher.iter(|| reference_27f087ab4cc653fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E157C11D23F5F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e157c11d23f5f52(regime);
                    bencher.iter(|| native_2e157c11d23f5f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E157C11D23F5F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e157c11d23f5f52(regime);
                    bencher.iter(|| rust_2e157c11d23f5f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E157C11D23F5F52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e157c11d23f5f52(regime);
                    bencher.iter(|| reference_2e157c11d23f5f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_351EAE1329632279.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_351eae1329632279(regime);
                    bencher.iter(|| native_351eae1329632279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_351EAE1329632279.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_351eae1329632279(regime);
                    bencher.iter(|| rust_351eae1329632279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_351EAE1329632279.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_351eae1329632279(regime);
                    bencher.iter(|| reference_351eae1329632279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59009251DC1CD069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59009251dc1cd069(regime);
                    bencher.iter(|| native_59009251dc1cd069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59009251DC1CD069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59009251dc1cd069(regime);
                    bencher.iter(|| rust_59009251dc1cd069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59009251DC1CD069.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59009251dc1cd069(regime);
                    bencher.iter(|| reference_59009251dc1cd069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_655C0CC9A8CDDF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_655c0cc9a8cddf41(regime);
                    bencher.iter(|| native_655c0cc9a8cddf41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_655C0CC9A8CDDF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_655c0cc9a8cddf41(regime);
                    bencher.iter(|| rust_655c0cc9a8cddf41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_655C0CC9A8CDDF41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_655c0cc9a8cddf41(regime);
                    bencher.iter(|| reference_655c0cc9a8cddf41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_665E561E79BC20B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_665e561e79bc20b7(regime);
                    bencher.iter(|| native_665e561e79bc20b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_665E561E79BC20B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_665e561e79bc20b7(regime);
                    bencher.iter(|| rust_665e561e79bc20b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_665E561E79BC20B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_665e561e79bc20b7(regime);
                    bencher.iter(|| reference_665e561e79bc20b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69B2911D0D8DFB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69b2911d0d8dfb3d(regime);
                    bencher.iter(|| native_69b2911d0d8dfb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69B2911D0D8DFB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69b2911d0d8dfb3d(regime);
                    bencher.iter(|| rust_69b2911d0d8dfb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69B2911D0D8DFB3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69b2911d0d8dfb3d(regime);
                    bencher.iter(|| reference_69b2911d0d8dfb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C2D8C47D4E8164F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c2d8c47d4e8164f(regime);
                    bencher.iter(|| native_6c2d8c47d4e8164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C2D8C47D4E8164F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c2d8c47d4e8164f(regime);
                    bencher.iter(|| rust_6c2d8c47d4e8164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C2D8C47D4E8164F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c2d8c47d4e8164f(regime);
                    bencher.iter(|| reference_6c2d8c47d4e8164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76CD424FA06B83E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76cd424fa06b83e5(regime);
                    bencher.iter(|| rust_76cd424fa06b83e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76CD424FA06B83E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76cd424fa06b83e5(regime);
                    bencher.iter(|| reference_76cd424fa06b83e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9068A73115D23777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9068a73115d23777(regime);
                    bencher.iter(|| native_9068a73115d23777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9068A73115D23777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9068a73115d23777(regime);
                    bencher.iter(|| rust_9068a73115d23777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9068A73115D23777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9068a73115d23777(regime);
                    bencher.iter(|| reference_9068a73115d23777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DEB0AA9ECE47D9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9deb0aa9ece47d9b(regime);
                    bencher.iter(|| native_9deb0aa9ece47d9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DEB0AA9ECE47D9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9deb0aa9ece47d9b(regime);
                    bencher.iter(|| rust_9deb0aa9ece47d9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DEB0AA9ECE47D9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9deb0aa9ece47d9b(regime);
                    bencher.iter(|| reference_9deb0aa9ece47d9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B085E6A32684E98C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b085e6a32684e98c(regime);
                    bencher.iter(|| native_b085e6a32684e98c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B085E6A32684E98C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b085e6a32684e98c(regime);
                    bencher.iter(|| rust_b085e6a32684e98c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B085E6A32684E98C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b085e6a32684e98c(regime);
                    bencher.iter(|| reference_b085e6a32684e98c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C330E331ACEA13C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c330e331acea13c3(regime);
                    bencher.iter(|| native_c330e331acea13c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C330E331ACEA13C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c330e331acea13c3(regime);
                    bencher.iter(|| rust_c330e331acea13c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C330E331ACEA13C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c330e331acea13c3(regime);
                    bencher.iter(|| reference_c330e331acea13c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF2F53FC1447DF84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df2f53fc1447df84(regime);
                    bencher.iter(|| native_df2f53fc1447df84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF2F53FC1447DF84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df2f53fc1447df84(regime);
                    bencher.iter(|| rust_df2f53fc1447df84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF2F53FC1447DF84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df2f53fc1447df84(regime);
                    bencher.iter(|| reference_df2f53fc1447df84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB182FDA1C0D8DC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb182fda1c0d8dc3(regime);
                    bencher.iter(|| native_eb182fda1c0d8dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB182FDA1C0D8DC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb182fda1c0d8dc3(regime);
                    bencher.iter(|| rust_eb182fda1c0d8dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB182FDA1C0D8DC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb182fda1c0d8dc3(regime);
                    bencher.iter(|| reference_eb182fda1c0d8dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA9FC0CECCDEFBFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa9fc0ceccdefbfe(regime);
                    bencher.iter(|| native_fa9fc0ceccdefbfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA9FC0CECCDEFBFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa9fc0ceccdefbfe(regime);
                    bencher.iter(|| rust_fa9fc0ceccdefbfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA9FC0CECCDEFBFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa9fc0ceccdefbfe(regime);
                    bencher.iter(|| reference_fa9fc0ceccdefbfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8D12413BC2E7260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8d12413bc2e7260(regime);
                    bencher.iter(|| native_e8d12413bc2e7260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8D12413BC2E7260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8d12413bc2e7260(regime);
                    bencher.iter(|| rust_e8d12413bc2e7260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8D12413BC2E7260.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8d12413bc2e7260(regime);
                    bencher.iter(|| reference_e8d12413bc2e7260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB6CB829F6494069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db6cb829f6494069(regime);
                    bencher.iter(|| native_db6cb829f6494069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB6CB829F6494069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db6cb829f6494069(regime);
                    bencher.iter(|| rust_db6cb829f6494069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB6CB829F6494069.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db6cb829f6494069(regime);
                    bencher.iter(|| reference_db6cb829f6494069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30D9D9A5F8F5F602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30d9d9a5f8f5f602(regime);
                    bencher.iter(|| native_30d9d9a5f8f5f602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30D9D9A5F8F5F602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30d9d9a5f8f5f602(regime);
                    bencher.iter(|| rust_30d9d9a5f8f5f602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30D9D9A5F8F5F602.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30d9d9a5f8f5f602(regime);
                    bencher.iter(|| reference_30d9d9a5f8f5f602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DA00246CE4B44E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3da00246ce4b44e9(regime);
                    bencher.iter(|| native_3da00246ce4b44e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DA00246CE4B44E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3da00246ce4b44e9(regime);
                    bencher.iter(|| rust_3da00246ce4b44e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DA00246CE4B44E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3da00246ce4b44e9(regime);
                    bencher.iter(|| reference_3da00246ce4b44e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A94EF837D43E3A0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a94ef837d43e3a0a(regime);
                    bencher.iter(|| rust_a94ef837d43e3a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A94EF837D43E3A0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a94ef837d43e3a0a(regime);
                    bencher.iter(|| reference_a94ef837d43e3a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAFDDF29AF641877.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aafddf29af641877(regime);
                    bencher.iter(|| rust_aafddf29af641877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAFDDF29AF641877.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aafddf29af641877(regime);
                    bencher.iter(|| reference_aafddf29af641877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDEC0CA93EA00AB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdec0ca93ea00ab3(regime);
                    bencher.iter(|| rust_cdec0ca93ea00ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDEC0CA93EA00AB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdec0ca93ea00ab3(regime);
                    bencher.iter(|| reference_cdec0ca93ea00ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC47273FD661719E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc47273fd661719e(regime);
                    bencher.iter(|| rust_fc47273fd661719e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC47273FD661719E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc47273fd661719e(regime);
                    bencher.iter(|| reference_fc47273fd661719e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09AB1A9F6BC36D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09ab1a9f6bc36d28(regime);
                    bencher.iter(|| rust_09ab1a9f6bc36d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09AB1A9F6BC36D28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09ab1a9f6bc36d28(regime);
                    bencher.iter(|| reference_09ab1a9f6bc36d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98B462834232AA1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98b462834232aa1c(regime);
                    bencher.iter(|| native_98b462834232aa1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98B462834232AA1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98b462834232aa1c(regime);
                    bencher.iter(|| rust_98b462834232aa1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98B462834232AA1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98b462834232aa1c(regime);
                    bencher.iter(|| reference_98b462834232aa1c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F44F889BFF58AF9B , REFERENCE_F44F889BFF58AF9B , NATIVE_7AF45FE731D27318 , RUST_7AF45FE731D27318 , REFERENCE_7AF45FE731D27318 , NATIVE_8807A388E096DD83 , RUST_8807A388E096DD83 , REFERENCE_8807A388E096DD83 , NATIVE_FB0487E85E8A8915 , RUST_FB0487E85E8A8915 , REFERENCE_FB0487E85E8A8915 , NATIVE_122D4B21338ADBDF , RUST_122D4B21338ADBDF , REFERENCE_122D4B21338ADBDF , NATIVE_2304462F31775485 , RUST_2304462F31775485 , REFERENCE_2304462F31775485 , NATIVE_27F087AB4CC653FB , RUST_27F087AB4CC653FB , REFERENCE_27F087AB4CC653FB , NATIVE_2E157C11D23F5F52 , RUST_2E157C11D23F5F52 , REFERENCE_2E157C11D23F5F52 , NATIVE_351EAE1329632279 , RUST_351EAE1329632279 , REFERENCE_351EAE1329632279 , NATIVE_59009251DC1CD069 , RUST_59009251DC1CD069 , REFERENCE_59009251DC1CD069 , NATIVE_655C0CC9A8CDDF41 , RUST_655C0CC9A8CDDF41 , REFERENCE_655C0CC9A8CDDF41 , NATIVE_665E561E79BC20B7 , RUST_665E561E79BC20B7 , REFERENCE_665E561E79BC20B7 , NATIVE_69B2911D0D8DFB3D , RUST_69B2911D0D8DFB3D , REFERENCE_69B2911D0D8DFB3D , NATIVE_6C2D8C47D4E8164F , RUST_6C2D8C47D4E8164F , REFERENCE_6C2D8C47D4E8164F , RUST_76CD424FA06B83E5 , REFERENCE_76CD424FA06B83E5 , NATIVE_9068A73115D23777 , RUST_9068A73115D23777 , REFERENCE_9068A73115D23777 , NATIVE_9DEB0AA9ECE47D9B , RUST_9DEB0AA9ECE47D9B , REFERENCE_9DEB0AA9ECE47D9B , NATIVE_B085E6A32684E98C , RUST_B085E6A32684E98C , REFERENCE_B085E6A32684E98C , NATIVE_C330E331ACEA13C3 , RUST_C330E331ACEA13C3 , REFERENCE_C330E331ACEA13C3 , NATIVE_DF2F53FC1447DF84 , RUST_DF2F53FC1447DF84 , REFERENCE_DF2F53FC1447DF84 , NATIVE_EB182FDA1C0D8DC3 , RUST_EB182FDA1C0D8DC3 , REFERENCE_EB182FDA1C0D8DC3 , NATIVE_FA9FC0CECCDEFBFE , RUST_FA9FC0CECCDEFBFE , REFERENCE_FA9FC0CECCDEFBFE , NATIVE_E8D12413BC2E7260 , RUST_E8D12413BC2E7260 , REFERENCE_E8D12413BC2E7260 , NATIVE_DB6CB829F6494069 , RUST_DB6CB829F6494069 , REFERENCE_DB6CB829F6494069 , NATIVE_30D9D9A5F8F5F602 , RUST_30D9D9A5F8F5F602 , REFERENCE_30D9D9A5F8F5F602 , NATIVE_3DA00246CE4B44E9 , RUST_3DA00246CE4B44E9 , REFERENCE_3DA00246CE4B44E9 , RUST_A94EF837D43E3A0A , REFERENCE_A94EF837D43E3A0A , RUST_AAFDDF29AF641877 , REFERENCE_AAFDDF29AF641877 , RUST_CDEC0CA93EA00AB3 , REFERENCE_CDEC0CA93EA00AB3 , RUST_FC47273FD661719E , REFERENCE_FC47273FD661719E , RUST_09AB1A9F6BC36D28 , REFERENCE_09AB1A9F6BC36D28 , NATIVE_98B462834232AA1C , RUST_98B462834232AA1C , REFERENCE_98B462834232AA1C] , } , } ,);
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
