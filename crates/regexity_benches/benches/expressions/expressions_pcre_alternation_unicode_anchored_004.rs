//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_004";
regexity::regex!(
    Native0,
    "\\A\\s*class\\s+(\\w|::)+\\s*<\\s*(\\w|::)+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\A\\s*class\\s+(\\w|::)+\\s*<\\s*(\\w|::)+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?s)^\\s*<think>.*?</think>(\\s*|$)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?s)^\\s*<think>.*?</think>(\\s*|$)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[^%]*%(?:postname|category|tag|author)%",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[^%]*%(?:postname|category|tag|author)%",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\A\\s*(?:<!doctype\\s+html|<html|<\\?xml[^>]*\\?>\\s*<html)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\A\\s*(?:<!doctype\\s+html|<html|<\\?xml[^>]*\\?>\\s*<html)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\s*(?:cls\\.|\\.)method\\(\"(\\w+)\"",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\s*(?:cls\\.|\\.)method\\(\"(\\w+)\"",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\s*(?:javascript|data|vbscript|file):",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^\\s*(?:javascript|data|vbscript|file):",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\s*(?:info|warn|xleak|flaky|nocache)\\b",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\s*(?:info|warn|xleak|flaky|nocache)\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^ *class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^ *class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^ *#(?: (.*)| *$)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^ *#(?: (.*)| *$)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^.{0,200}?((?:[A-Za-z][A-Za-z0-9 -]{0,50}|)[^C][^Uu][Bb]ot)\\b(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^.{0,200}?((?:[A-Za-z][A-Za-z0-9 -]{0,50}|)[^C][^Uu][Bb]ot)\\b(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^.{0,200}?((?:[A-z0-9]{1,50}|[A-z\\-]{1,50} ?|)(?: the |)(?:[Ss][Pp][Ii][Dd][Ee][Rr]|[Ss]crape|[Cc][Rr][Aa][Ww][Ll])[A-z0-9]{0,50})(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^.{0,200}?((?:[A-z0-9]{1,50}|[A-z\\-]{1,50} ?|)(?: the |)(?:[Ss][Pp][Ii][Dd][Ee][Rr]|[Ss]crape|[Cc][Rr][Aa][Ww][Ll])[A-z0-9]{0,50})(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^.{0,200}?(?:\\/[A-Za-z0-9\\.]{0,50}|) {0,2}([A-Za-z0-9 \\-_\\!\\[\\]:]{0,50}(?:[Aa]rchiver|[Ii]ndexer|[Ss]craper|[Bb]ot|[Ss]pider|[Cc]rawl[a-z]{0,50}))[/ ](\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^.{0,200}?(?:\\/[A-Za-z0-9\\.]{0,50}|) {0,2}([A-Za-z0-9 \\-_\\!\\[\\]:]{0,50}(?:[Aa]rchiver|[Ii]ndexer|[Ss]craper|[Bb]ot|[Ss]pider|[Cc]rawl[a-z]{0,50}))[/ ](\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^.{0,100}?(?:(?:iPhone|Windows CE|Windows Phone|Android).{0,300}(?:(?:Bot|Yeti)-Mobile|YRSpider|BingPreview|bots?/\\d|(?:bot|spider)\\.html|Google-InspectionTool)|AdsBot-Google-Mobile.{0,200}iPhone)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^.{0,100}?(?:(?:iPhone|Windows CE|Windows Phone|Android).{0,300}(?:(?:Bot|Yeti)-Mobile|YRSpider|BingPreview|bots?/\\d|(?:bot|spider)\\.html|Google-InspectionTool)|AdsBot-Google-Mobile.{0,200}iPhone)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^.{0,100}?(?:DoCoMo|\\bMOT\\b|\\bLG\\b|Nokia|Samsung|SonyEricsson).{0,200}(?:(?:Bot|Yeti)-Mobile|bots?/\\d|(?:bot|crawler)\\.html|(?:jump|google|Wukong)bot|ichiro/mobile|/spider|YahooSeeker)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^.{0,100}?(?:DoCoMo|\\bMOT\\b|\\bLG\\b|Nokia|Samsung|SonyEricsson).{0,200}(?:(?:Bot|Yeti)-Mobile|bots?/\\d|(?:bot|crawler)\\.html|(?:jump|google|Wukong)bot|ichiro/mobile|/spider|YahooSeeker)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(/usr/bin/)?((g|clang|c)\\+\\+)(\\s|$)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(/usr/bin/)?((g|clang|c)\\+\\+)(\\s|$)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(/usr/bin/)?(gcc|clang|cc|c[89]9)(\\s|$)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(/usr/bin/)?(gcc|clang|cc|c[89]9)(\\s|$)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^.{0,100}(bot|BUbiNG|zao|borg|DBot|oegp|silk|Xenu|zeal|^NING|CCBot|crawl|htdig|lycos|slurp|teoma|voila|yahoo|Sogou|CiBra|Nutch|^Java/|^JNLP/|Daumoa|Daum|Genieo|ichiro|larbin|pompos|Scrapy|snappy|speedy|spider|msnbot|msrbot|vortex|^vortex|crawler|favicon|indexer|Riddler|scooter|scraper|scrubby|WhatWeb|WinHTTP|bingbot|BingPreview|openbot|gigabot|furlbot|polybot|seekbot|^voyager|archiver|Icarus6j|mogimogi|Netvibes|blitzbot|altavista|charlotte|findlinks|Retreiver|TLSProber|WordPress|SeznamBot|ProoXiBot|wsr\\-agent|Squrl Java|EtaoSpider|PaperLiBot|SputnikBot|A6\\-Indexer|netresearch|searchsight|baiduspider|YisouSpider|ICC\\-Crawler|http%20client|Python-urllib|dataparksearch|converacrawler|Screaming Frog|AppEngine-Google|YahooCacheSystem|fast\\-webcrawler|Sogou Pic Spider|semanticdiscovery|Innovazion Crawler|facebookexternalhit|Google.{0,200}/\\+/web/snippet|Google-HTTP-Java-Client|BlogBridge|IlTrovatore-Setaccio|InternetArchive|GomezAgent|WebThumbnail|heritrix|NewsGator|PagePeeker|Reaper|ZooShot|holmes|NL-Crawler|Pingdom|StatusCake|WhatsApp|masscan|Google Web Preview|Qwantify|Yeti|OgScrper|RecipeRadar|GPTBot|Google-InspectionTool)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^.{0,100}(bot|BUbiNG|zao|borg|DBot|oegp|silk|Xenu|zeal|^NING|CCBot|crawl|htdig|lycos|slurp|teoma|voila|yahoo|Sogou|CiBra|Nutch|^Java/|^JNLP/|Daumoa|Daum|Genieo|ichiro|larbin|pompos|Scrapy|snappy|speedy|spider|msnbot|msrbot|vortex|^vortex|crawler|favicon|indexer|Riddler|scooter|scraper|scrubby|WhatWeb|WinHTTP|bingbot|BingPreview|openbot|gigabot|furlbot|polybot|seekbot|^voyager|archiver|Icarus6j|mogimogi|Netvibes|blitzbot|altavista|charlotte|findlinks|Retreiver|TLSProber|WordPress|SeznamBot|ProoXiBot|wsr\\-agent|Squrl Java|EtaoSpider|PaperLiBot|SputnikBot|A6\\-Indexer|netresearch|searchsight|baiduspider|YisouSpider|ICC\\-Crawler|http%20client|Python-urllib|dataparksearch|converacrawler|Screaming Frog|AppEngine-Google|YahooCacheSystem|fast\\-webcrawler|Sogou Pic Spider|semanticdiscovery|Innovazion Crawler|facebookexternalhit|Google.{0,200}/\\+/web/snippet|Google-HTTP-Java-Client|BlogBridge|IlTrovatore-Setaccio|InternetArchive|GomezAgent|WebThumbnail|heritrix|NewsGator|PagePeeker|Reaper|ZooShot|holmes|NL-Crawler|Pingdom|StatusCake|WhatsApp|masscan|Google Web Preview|Qwantify|Yeti|OgScrper|RecipeRadar|GPTBot|Google-InspectionTool)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:non-empty-)?(?:list|array)<[^>]*?([\\w\\\\]+)>$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?:non-empty-)?(?:list|array)<[^>]*?([\\w\\\\]+)>$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^data:(image/(?:jpe?g|gif|png));?(base64)?,(.+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^data:(image/(?:jpe?g|gif|png));?(base64)?,(.+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\* (.+?)\\s+([a-f0-9]{40})(?:\\s|$)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\* (.+?)\\s+([a-f0-9]{40})(?:\\s|$)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\A'(([^'\\\\]|\\\\.)*)'", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\A'(([^'\\\\]|\\\\.)*)'", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\A\"(([^\"\\\\]|\\\\.)*)\"", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\A\"(([^\"\\\\]|\\\\.)*)\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\"([^\"]*)\"(\\s+|$)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\"([^\"]*)\"(\\s+|$)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^'([^']*)'(\\s+|$)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^'([^']*)'(\\s+|$)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^http://([^/]*)\\.(sf|sourceforge)\\.net(/|$)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^http://([^/]*)\\.(sf|sourceforge)\\.net(/|$)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^/(user)/(.*)\\.(txt|md|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^/(user)/(.*)\\.(txt|md|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^%((token)|type)\\s+<(\\w+)>\\s+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^%((token)|type)\\s+<(\\w+)>\\s+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^172\\.(1[6-9]|2\\d|30|31)\\..*", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^172\\.(1[6-9]|2\\d|30|31)\\..*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^image(\\/.+|$)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^image(\\/.+|$)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^-(-|\\.$|[^\\d.])", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^-(-|\\.$|[^\\d.])", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^widgetFunnels(funnelReportTable|funnelReport).*?idFunnel(\\d+)(?:\\D|$)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^widgetFunnels(funnelReportTable|funnelReport).*?idFunnel(\\d+)(?:\\D|$)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^I have the following (draft|post)s? within the \"(.*)\" directory:$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^I have the following (draft|post)s? within the \"(.*)\" directory:$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7198usize,
        id: "1e8abf34ce9c8ac1",
        pattern: "\\A\\s*class\\s+(\\w|::)+\\s*<\\s*(\\w|::)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/commented_keyword.rb",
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
        index: 1732usize,
        id: "3e92ed486f677195",
        pattern: "(?s)^\\s*<think>.*?</think>(\\s*|$)",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/mod.rs#L39",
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
        index: 11331usize,
        id: "87fd05fed6cb4d40",
        pattern: "^[^%]*%(?:postname|category|tag|author)%",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-rewrite.php",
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
        index: 7190usize,
        id: "8e313124117f61b9",
        pattern: "\\A\\s*(?:<!doctype\\s+html|<html|<\\?xml[^>]*\\?>\\s*<html)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/exceptions.rb",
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
        index: 12061usize,
        id: "1e690da2d427fcca",
        pattern: "^\\s*(?:cls\\.|\\.)method\\(\"(\\w+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/side-by-side.php",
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
        index: 12066usize,
        id: "3eb0e302f579d300",
        pattern: "^\\s*(?:javascript|data|vbscript|file):",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/Tools/DashboardURLValidator.php",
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
        index: 12065usize,
        id: "41da547f3b45ff0d",
        pattern: "^\\s*(?:info|warn|xleak|flaky|nocache)\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/TestCase.php",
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
        index: 8591usize,
        id: "72917f0f1c71b355",
        pattern: "^ *class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 8585usize,
        id: "fc40e3823d16cd59",
        pattern: "^ *#(?: (.*)| *$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 10416usize,
        id: "d2e00a1f8f37ca78",
        pattern: "^.{0,200}?((?:[A-Za-z][A-Za-z0-9 -]{0,50}|)[^C][^Uu][Bb]ot)\\b(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10417usize,
        id: "23370bf4310a5f71",
        pattern: "^.{0,200}?((?:[A-z0-9]{1,50}|[A-z\\-]{1,50} ?|)(?: the |)(?:[Ss][Pp][Ii][Dd][Ee][Rr]|[Ss]crape|[Cc][Rr][Aa][Ww][Ll])[A-z0-9]{0,50})(?:(?:[ /]| v)(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10418usize,
        id: "ddbc6e1aded6dc0c",
        pattern: "^.{0,200}?(?:\\/[A-Za-z0-9\\.]{0,50}|) {0,2}([A-Za-z0-9 \\-_\\!\\[\\]:]{0,50}(?:[Aa]rchiver|[Ii]ndexer|[Ss]craper|[Bb]ot|[Ss]pider|[Cc]rawl[a-z]{0,50}))[/ ](\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10414usize,
        id: "14099aa178cbd2b3",
        pattern: "^.{0,100}?(?:(?:iPhone|Windows CE|Windows Phone|Android).{0,300}(?:(?:Bot|Yeti)-Mobile|YRSpider|BingPreview|bots?/\\d|(?:bot|spider)\\.html|Google-InspectionTool)|AdsBot-Google-Mobile.{0,200}iPhone)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10415usize,
        id: "99ac0ca273017402",
        pattern: "^.{0,100}?(?:DoCoMo|\\bMOT\\b|\\bLG\\b|Nokia|Samsung|SonyEricsson).{0,200}(?:(?:Bot|Yeti)-Mobile|bots?/\\d|(?:bot|crawler)\\.html|(?:jump|google|Wukong)bot|ichiro/mobile|/spider|YahooSeeker)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 8969usize,
        id: "a59d485ff63f45ec",
        pattern: "^(/usr/bin/)?((g|clang|c)\\+\\+)(\\s|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 8970usize,
        id: "bb28801d28c7ec99",
        pattern: "^(/usr/bin/)?(gcc|clang|cc|c[89]9)(\\s|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 10413usize,
        id: "0b78ab6073dacb0e",
        pattern: "^.{0,100}(bot|BUbiNG|zao|borg|DBot|oegp|silk|Xenu|zeal|^NING|CCBot|crawl|htdig|lycos|slurp|teoma|voila|yahoo|Sogou|CiBra|Nutch|^Java/|^JNLP/|Daumoa|Daum|Genieo|ichiro|larbin|pompos|Scrapy|snappy|speedy|spider|msnbot|msrbot|vortex|^vortex|crawler|favicon|indexer|Riddler|scooter|scraper|scrubby|WhatWeb|WinHTTP|bingbot|BingPreview|openbot|gigabot|furlbot|polybot|seekbot|^voyager|archiver|Icarus6j|mogimogi|Netvibes|blitzbot|altavista|charlotte|findlinks|Retreiver|TLSProber|WordPress|SeznamBot|ProoXiBot|wsr\\-agent|Squrl Java|EtaoSpider|PaperLiBot|SputnikBot|A6\\-Indexer|netresearch|searchsight|baiduspider|YisouSpider|ICC\\-Crawler|http%20client|Python-urllib|dataparksearch|converacrawler|Screaming Frog|AppEngine-Google|YahooCacheSystem|fast\\-webcrawler|Sogou Pic Spider|semanticdiscovery|Innovazion Crawler|facebookexternalhit|Google.{0,200}/\\+/web/snippet|Google-HTTP-Java-Client|BlogBridge|IlTrovatore-Setaccio|InternetArchive|GomezAgent|WebThumbnail|heritrix|NewsGator|PagePeeker|Reaper|ZooShot|holmes|NL-Crawler|Pingdom|StatusCake|WhatsApp|masscan|Google Web Preview|Qwantify|Yeti|OgScrper|RecipeRadar|GPTBot|Google-InspectionTool)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9297usize,
        id: "b81d64311f5258b7",
        pattern: "^(?:non-empty-)?(?:list|array)<[^>]*?([\\w\\\\]+)>$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Input/File/InputFileType.php",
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
        index: 12449usize,
        id: "e3751d0ce51817ff",
        pattern: "^data:(image/(?:jpe?g|gif|png));?(base64)?,(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 11741usize,
        id: "d29de0a362ecbe84",
        pattern: "^\\* (.+?)\\s+([a-f0-9]{40})(?:\\s|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Processor/GitProcessor.php",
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
        index: 6969usize,
        id: "0508a0cbe58201fb",
        pattern: "\\A'(([^'\\\\]|\\\\.)*)'",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Text/ParseWords.pm",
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
        index: 6963usize,
        id: "7ad78da2bc654c06",
        pattern: "\\A\"(([^\"\\\\]|\\\\.)*)\"",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Text/ParseWords.pm",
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
        index: 8620usize,
        id: "5e6cbf88a6ee22a1",
        pattern: "^\"([^\"]*)\"(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 8721usize,
        id: "6df1794f67279c7c",
        pattern: "^'([^']*)'(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 12579usize,
        id: "31ffaea1472380a4",
        pattern: "^http://([^/]*)\\.(sf|sourceforge)\\.net(/|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 10434usize,
        id: "3b4dc5f026b1ad4e",
        pattern: "^/(user)/(.*)\\.(txt|md|json|yaml|yml|php|pl|py|cgi|twig|sh|bat)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/router.php",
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
        index: 8705usize,
        id: "b39cfeca90a7fdce",
        pattern: "^%((token)|type)\\s+<(\\w+)>\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 10517usize,
        id: "aa4ae50e7e4cd196",
        pattern: "^172\\.(1[6-9]|2\\d|30|31)\\..*",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 12672usize,
        id: "ffb6a1c826e5bf3b",
        pattern: "^image(\\/.+|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actiontext/lib/action_text/attachables/remote_image.rb",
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
        index: 10296usize,
        id: "f082ce94b93d6762",
        pattern: "^-(-|\\.$|[^\\d.])",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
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
        index: 12949usize,
        id: "7cecbc3b4d53432d",
        pattern: "^widgetFunnels(funnelReportTable|funnelReport).*?idFunnel(\\d+)(?:\\D|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/ScheduledReports/WidgetReportMapper.php",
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
        index: 10758usize,
        id: "e5be09df3a3913e6",
        pattern: "^I have the following (draft|post)s? within the \"(.*)\" directory:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
    fn setup_rust_1e8abf34ce9c8ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E8ABF34CE9C8AC1,
        GROUP_NAME,
        "count_rust_a_s_class_s_1e8abf34ce9c8ac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e8abf34ce9c8ac1)]
    fn rust_1e8abf34ce9c8ac1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e8abf34ce9c8ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e8abf34ce9c8ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E8ABF34CE9C8AC1,
        GROUP_NAME,
        "count_rust_a_s_class_s_1e8abf34ce9c8ac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e8abf34ce9c8ac1)]
    fn reference_1e8abf34ce9c8ac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e8abf34ce9c8ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e92ed486f677195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E92ED486F677195,
        GROUP_NAME,
        "count_pcre_s_s_think_think_3e92ed486f677195"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e92ed486f677195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e92ed486f677195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e92ed486f677195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e92ed486f677195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e92ed486f677195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e92ed486f677195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e92ed486f677195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e92ed486f677195)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e92ed486f677195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e92ed486f677195)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e92ed486f677195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e92ed486f677195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e92ed486f677195)]
    fn native_3e92ed486f677195(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e92ed486f677195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e92ed486f677195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E92ED486F677195,
        GROUP_NAME,
        "count_rust_s_s_think_think_3e92ed486f677195"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e92ed486f677195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e92ed486f677195)]
    fn rust_3e92ed486f677195(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e92ed486f677195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e92ed486f677195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E92ED486F677195,
        GROUP_NAME,
        "count_rust_s_s_think_think_3e92ed486f677195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e92ed486f677195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e92ed486f677195)]
    fn reference_3e92ed486f677195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e92ed486f677195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87fd05fed6cb4d40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87FD05FED6CB4D40,
        GROUP_NAME,
        "count_rust_postname_category_tag_author_87fd05fed6cb4d40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87fd05fed6cb4d40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87fd05fed6cb4d40)]
    fn rust_87fd05fed6cb4d40(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87fd05fed6cb4d40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87fd05fed6cb4d40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87FD05FED6CB4D40,
        GROUP_NAME,
        "count_rust_postname_category_tag_author_87fd05fed6cb4d40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87fd05fed6cb4d40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87fd05fed6cb4d40)]
    fn reference_87fd05fed6cb4d40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87fd05fed6cb4d40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e313124117f61b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E313124117F61B9,
        GROUP_NAME,
        "count_rust_a_s_doctype_s_8e313124117f61b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e313124117f61b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e313124117f61b9)]
    fn rust_8e313124117f61b9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e313124117f61b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e313124117f61b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E313124117F61B9,
        GROUP_NAME,
        "count_rust_a_s_doctype_s_8e313124117f61b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e313124117f61b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e313124117f61b9)]
    fn reference_8e313124117f61b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e313124117f61b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e690da2d427fcca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E690DA2D427FCCA,
        GROUP_NAME,
        "count_pcre_s_cls_method_w_1e690da2d427fcca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e690da2d427fcca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e690da2d427fcca)]
    fn native_1e690da2d427fcca(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e690da2d427fcca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e690da2d427fcca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E690DA2D427FCCA,
        GROUP_NAME,
        "count_rust_s_cls_method_w_1e690da2d427fcca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e690da2d427fcca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e690da2d427fcca)]
    fn rust_1e690da2d427fcca(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e690da2d427fcca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e690da2d427fcca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E690DA2D427FCCA,
        GROUP_NAME,
        "count_rust_s_cls_method_w_1e690da2d427fcca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e690da2d427fcca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e690da2d427fcca)]
    fn reference_1e690da2d427fcca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e690da2d427fcca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eb0e302f579d300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EB0E302F579D300,
        GROUP_NAME,
        "count_rust_s_javascript_data_vbscript_3eb0e302f579d300"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eb0e302f579d300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eb0e302f579d300)]
    fn rust_3eb0e302f579d300(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eb0e302f579d300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eb0e302f579d300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EB0E302F579D300,
        GROUP_NAME,
        "count_rust_s_javascript_data_vbscript_3eb0e302f579d300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eb0e302f579d300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eb0e302f579d300)]
    fn reference_3eb0e302f579d300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eb0e302f579d300"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41da547f3b45ff0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41DA547F3B45FF0D,
        GROUP_NAME,
        "count_rust_s_info_warn_xleak_41da547f3b45ff0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41da547f3b45ff0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41da547f3b45ff0d)]
    fn rust_41da547f3b45ff0d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41da547f3b45ff0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41da547f3b45ff0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41DA547F3B45FF0D,
        GROUP_NAME,
        "count_rust_s_info_warn_xleak_41da547f3b45ff0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41da547f3b45ff0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41da547f3b45ff0d)]
    fn reference_41da547f3b45ff0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41da547f3b45ff0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72917f0f1c71b355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72917F0F1C71B355,
        GROUP_NAME,
        "count_pcre_class_s_logstash_outputs_72917f0f1c71b355"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::space_run(args = (8usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::alternating(args = (10usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72917f0f1c71b355)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72917f0f1c71b355)]
    fn native_72917f0f1c71b355(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72917f0f1c71b355"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72917f0f1c71b355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72917F0F1C71B355,
        GROUP_NAME,
        "count_rust_class_s_logstash_outputs_72917f0f1c71b355"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72917f0f1c71b355)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72917f0f1c71b355)]
    fn rust_72917f0f1c71b355(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72917f0f1c71b355"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72917f0f1c71b355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72917F0F1C71B355,
        GROUP_NAME,
        "count_rust_class_s_logstash_outputs_72917f0f1c71b355"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72917f0f1c71b355)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72917f0f1c71b355)]
    fn reference_72917f0f1c71b355(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72917f0f1c71b355"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc40e3823d16cd59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC40E3823D16CD59,
        GROUP_NAME,
        "count_pcre_pattern_fc40e3823d16cd59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc40e3823d16cd59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc40e3823d16cd59)]
    fn native_fc40e3823d16cd59(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc40e3823d16cd59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc40e3823d16cd59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC40E3823D16CD59,
        GROUP_NAME,
        "count_rust_pattern_fc40e3823d16cd59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc40e3823d16cd59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc40e3823d16cd59)]
    fn rust_fc40e3823d16cd59(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc40e3823d16cd59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc40e3823d16cd59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC40E3823D16CD59,
        GROUP_NAME,
        "count_rust_pattern_fc40e3823d16cd59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc40e3823d16cd59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc40e3823d16cd59)]
    fn reference_fc40e3823d16cd59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc40e3823d16cd59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2e00a1f8f37ca78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2E00A1F8F37CA78,
        GROUP_NAME,
        "count_pcre_0_200_a_za_d2e00a1f8f37ca78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2e00a1f8f37ca78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2e00a1f8f37ca78)]
    fn native_d2e00a1f8f37ca78(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2e00a1f8f37ca78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2e00a1f8f37ca78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2E00A1F8F37CA78,
        GROUP_NAME,
        "count_rust_0_200_a_za_d2e00a1f8f37ca78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2e00a1f8f37ca78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2e00a1f8f37ca78)]
    fn rust_d2e00a1f8f37ca78(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2e00a1f8f37ca78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2e00a1f8f37ca78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2E00A1F8F37CA78,
        GROUP_NAME,
        "count_rust_0_200_a_za_d2e00a1f8f37ca78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2e00a1f8f37ca78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2e00a1f8f37ca78)]
    fn reference_d2e00a1f8f37ca78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2e00a1f8f37ca78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23370bf4310a5f71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23370BF4310A5F71,
        GROUP_NAME,
        "count_pcre_0_200_a_z0_23370bf4310a5f71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::space_run(args = (8usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::alternating(args = (10usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23370bf4310a5f71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23370bf4310a5f71)]
    fn native_23370bf4310a5f71(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23370bf4310a5f71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23370bf4310a5f71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23370BF4310A5F71,
        GROUP_NAME,
        "count_rust_0_200_a_z0_23370bf4310a5f71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23370bf4310a5f71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23370bf4310a5f71)]
    fn rust_23370bf4310a5f71(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23370bf4310a5f71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23370bf4310a5f71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23370BF4310A5F71,
        GROUP_NAME,
        "count_rust_0_200_a_z0_23370bf4310a5f71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23370bf4310a5f71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23370bf4310a5f71)]
    fn reference_23370bf4310a5f71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23370bf4310a5f71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddbc6e1aded6dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDBC6E1ADED6DC0C,
        GROUP_NAME,
        "count_pcre_0_200_a_za_ddbc6e1aded6dc0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddbc6e1aded6dc0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddbc6e1aded6dc0c)]
    fn native_ddbc6e1aded6dc0c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddbc6e1aded6dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddbc6e1aded6dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDBC6E1ADED6DC0C,
        GROUP_NAME,
        "count_rust_0_200_a_za_ddbc6e1aded6dc0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddbc6e1aded6dc0c)]
    fn rust_ddbc6e1aded6dc0c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddbc6e1aded6dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddbc6e1aded6dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDBC6E1ADED6DC0C,
        GROUP_NAME,
        "count_rust_0_200_a_za_ddbc6e1aded6dc0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddbc6e1aded6dc0c)]
    fn reference_ddbc6e1aded6dc0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddbc6e1aded6dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14099aa178cbd2b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14099AA178CBD2B3,
        GROUP_NAME,
        "count_rust_0_100_iphone_windows_14099aa178cbd2b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14099aa178cbd2b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14099aa178cbd2b3)]
    fn rust_14099aa178cbd2b3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14099aa178cbd2b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14099aa178cbd2b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14099AA178CBD2B3,
        GROUP_NAME,
        "count_rust_0_100_iphone_windows_14099aa178cbd2b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14099aa178cbd2b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14099aa178cbd2b3)]
    fn reference_14099aa178cbd2b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14099aa178cbd2b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99ac0ca273017402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99AC0CA273017402,
        GROUP_NAME,
        "count_rust_0_100_docomo_bmot_99ac0ca273017402"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99ac0ca273017402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99ac0ca273017402)]
    fn rust_99ac0ca273017402(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99ac0ca273017402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99ac0ca273017402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99AC0CA273017402,
        GROUP_NAME,
        "count_rust_0_100_docomo_bmot_99ac0ca273017402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99ac0ca273017402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99ac0ca273017402)]
    fn reference_99ac0ca273017402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99ac0ca273017402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a59d485ff63f45ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A59D485FF63F45EC,
        GROUP_NAME,
        "count_pcre_usr_bin_g_clang_a59d485ff63f45ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a59d485ff63f45ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a59d485ff63f45ec)]
    fn native_a59d485ff63f45ec(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a59d485ff63f45ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a59d485ff63f45ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A59D485FF63F45EC,
        GROUP_NAME,
        "count_rust_usr_bin_g_clang_a59d485ff63f45ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a59d485ff63f45ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a59d485ff63f45ec)]
    fn rust_a59d485ff63f45ec(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a59d485ff63f45ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a59d485ff63f45ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A59D485FF63F45EC,
        GROUP_NAME,
        "count_rust_usr_bin_g_clang_a59d485ff63f45ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a59d485ff63f45ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a59d485ff63f45ec)]
    fn reference_a59d485ff63f45ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a59d485ff63f45ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb28801d28c7ec99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB28801D28C7EC99,
        GROUP_NAME,
        "count_pcre_usr_bin_gcc_clang_bb28801d28c7ec99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb28801d28c7ec99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb28801d28c7ec99)]
    fn native_bb28801d28c7ec99(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb28801d28c7ec99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb28801d28c7ec99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB28801D28C7EC99,
        GROUP_NAME,
        "count_rust_usr_bin_gcc_clang_bb28801d28c7ec99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb28801d28c7ec99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb28801d28c7ec99)]
    fn rust_bb28801d28c7ec99(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb28801d28c7ec99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb28801d28c7ec99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB28801D28C7EC99,
        GROUP_NAME,
        "count_rust_usr_bin_gcc_clang_bb28801d28c7ec99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb28801d28c7ec99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb28801d28c7ec99)]
    fn reference_bb28801d28c7ec99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb28801d28c7ec99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b78ab6073dacb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B78AB6073DACB0E,
        GROUP_NAME,
        "count_pcre_0_100_bot_bubing_0b78ab6073dacb0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b78ab6073dacb0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b78ab6073dacb0e)]
    fn native_0b78ab6073dacb0e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b78ab6073dacb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b78ab6073dacb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B78AB6073DACB0E,
        GROUP_NAME,
        "count_rust_0_100_bot_bubing_0b78ab6073dacb0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b78ab6073dacb0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b78ab6073dacb0e)]
    fn rust_0b78ab6073dacb0e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b78ab6073dacb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b78ab6073dacb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B78AB6073DACB0E,
        GROUP_NAME,
        "count_rust_0_100_bot_bubing_0b78ab6073dacb0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b78ab6073dacb0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b78ab6073dacb0e)]
    fn reference_0b78ab6073dacb0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b78ab6073dacb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b81d64311f5258b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B81D64311F5258B7,
        GROUP_NAME,
        "count_pcre_non_empty_list_array_b81d64311f5258b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b81d64311f5258b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b81d64311f5258b7)]
    fn native_b81d64311f5258b7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b81d64311f5258b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b81d64311f5258b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B81D64311F5258B7,
        GROUP_NAME,
        "count_rust_non_empty_list_array_b81d64311f5258b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b81d64311f5258b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b81d64311f5258b7)]
    fn rust_b81d64311f5258b7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b81d64311f5258b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b81d64311f5258b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B81D64311F5258B7,
        GROUP_NAME,
        "count_rust_non_empty_list_array_b81d64311f5258b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b81d64311f5258b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b81d64311f5258b7)]
    fn reference_b81d64311f5258b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b81d64311f5258b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3751d0ce51817ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3751D0CE51817FF,
        GROUP_NAME,
        "count_pcre_data_image_jpe_g_e3751d0ce51817ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3751d0ce51817ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3751d0ce51817ff)]
    fn native_e3751d0ce51817ff(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3751d0ce51817ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3751d0ce51817ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3751D0CE51817FF,
        GROUP_NAME,
        "count_rust_data_image_jpe_g_e3751d0ce51817ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3751d0ce51817ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3751d0ce51817ff)]
    fn rust_e3751d0ce51817ff(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3751d0ce51817ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3751d0ce51817ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3751D0CE51817FF,
        GROUP_NAME,
        "count_rust_data_image_jpe_g_e3751d0ce51817ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3751d0ce51817ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3751d0ce51817ff)]
    fn reference_e3751d0ce51817ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3751d0ce51817ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d29de0a362ecbe84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D29DE0A362ECBE84,
        GROUP_NAME,
        "count_pcre_s_a_f0_9_d29de0a362ecbe84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::space_run(args = (8usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::alternating(args = (10usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d29de0a362ecbe84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d29de0a362ecbe84)]
    fn native_d29de0a362ecbe84(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d29de0a362ecbe84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d29de0a362ecbe84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D29DE0A362ECBE84,
        GROUP_NAME,
        "count_rust_s_a_f0_9_d29de0a362ecbe84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d29de0a362ecbe84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d29de0a362ecbe84)]
    fn rust_d29de0a362ecbe84(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d29de0a362ecbe84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d29de0a362ecbe84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D29DE0A362ECBE84,
        GROUP_NAME,
        "count_rust_s_a_f0_9_d29de0a362ecbe84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d29de0a362ecbe84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d29de0a362ecbe84)]
    fn reference_d29de0a362ecbe84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d29de0a362ecbe84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0508a0cbe58201fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0508A0CBE58201FB, GROUP_NAME, "count_rust_a_0508a0cbe58201fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0508a0cbe58201fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0508a0cbe58201fb)]
    fn rust_0508a0cbe58201fb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0508a0cbe58201fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0508a0cbe58201fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0508A0CBE58201FB,
        GROUP_NAME,
        "count_rust_a_0508a0cbe58201fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0508a0cbe58201fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0508a0cbe58201fb)]
    fn reference_0508a0cbe58201fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0508a0cbe58201fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ad78da2bc654c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7AD78DA2BC654C06, GROUP_NAME, "count_rust_a_7ad78da2bc654c06")]
    #[bench::empty(args = (0usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ad78da2bc654c06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ad78da2bc654c06)]
    fn rust_7ad78da2bc654c06(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ad78da2bc654c06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ad78da2bc654c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AD78DA2BC654C06,
        GROUP_NAME,
        "count_rust_a_7ad78da2bc654c06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ad78da2bc654c06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ad78da2bc654c06)]
    fn reference_7ad78da2bc654c06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ad78da2bc654c06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e6cbf88a6ee22a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5E6CBF88A6EE22A1, GROUP_NAME, "count_pcre_s_5e6cbf88a6ee22a1")]
    #[bench::empty(args = (0usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e6cbf88a6ee22a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e6cbf88a6ee22a1)]
    fn native_5e6cbf88a6ee22a1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e6cbf88a6ee22a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e6cbf88a6ee22a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E6CBF88A6EE22A1, GROUP_NAME, "count_rust_s_5e6cbf88a6ee22a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e6cbf88a6ee22a1)]
    fn rust_5e6cbf88a6ee22a1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e6cbf88a6ee22a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e6cbf88a6ee22a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E6CBF88A6EE22A1,
        GROUP_NAME,
        "count_rust_s_5e6cbf88a6ee22a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e6cbf88a6ee22a1)]
    fn reference_5e6cbf88a6ee22a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e6cbf88a6ee22a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6df1794f67279c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6DF1794F67279C7C, GROUP_NAME, "count_pcre_s_6df1794f67279c7c")]
    #[bench::empty(args = (0usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6df1794f67279c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6df1794f67279c7c)]
    fn native_6df1794f67279c7c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6df1794f67279c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6df1794f67279c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6DF1794F67279C7C, GROUP_NAME, "count_rust_s_6df1794f67279c7c")]
    #[bench::empty(args = (0usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6df1794f67279c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6df1794f67279c7c)]
    fn rust_6df1794f67279c7c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6df1794f67279c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6df1794f67279c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DF1794F67279C7C,
        GROUP_NAME,
        "count_rust_s_6df1794f67279c7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6df1794f67279c7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6df1794f67279c7c)]
    fn reference_6df1794f67279c7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6df1794f67279c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31ffaea1472380a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31FFAEA1472380A4,
        GROUP_NAME,
        "count_pcre_http_sf_sourceforge_net_31ffaea1472380a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31ffaea1472380a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31ffaea1472380a4)]
    fn native_31ffaea1472380a4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31ffaea1472380a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31ffaea1472380a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31FFAEA1472380A4,
        GROUP_NAME,
        "count_rust_http_sf_sourceforge_net_31ffaea1472380a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31ffaea1472380a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31ffaea1472380a4)]
    fn rust_31ffaea1472380a4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31ffaea1472380a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31ffaea1472380a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31FFAEA1472380A4,
        GROUP_NAME,
        "count_rust_http_sf_sourceforge_net_31ffaea1472380a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31ffaea1472380a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31ffaea1472380a4)]
    fn reference_31ffaea1472380a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31ffaea1472380a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b4dc5f026b1ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B4DC5F026B1AD4E,
        GROUP_NAME,
        "count_pcre_user_txt_md_json_3b4dc5f026b1ad4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b4dc5f026b1ad4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b4dc5f026b1ad4e)]
    fn native_3b4dc5f026b1ad4e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b4dc5f026b1ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b4dc5f026b1ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B4DC5F026B1AD4E,
        GROUP_NAME,
        "count_rust_user_txt_md_json_3b4dc5f026b1ad4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b4dc5f026b1ad4e)]
    fn rust_3b4dc5f026b1ad4e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b4dc5f026b1ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b4dc5f026b1ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B4DC5F026B1AD4E,
        GROUP_NAME,
        "count_rust_user_txt_md_json_3b4dc5f026b1ad4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b4dc5f026b1ad4e)]
    fn reference_3b4dc5f026b1ad4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b4dc5f026b1ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b39cfeca90a7fdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B39CFECA90A7FDCE,
        GROUP_NAME,
        "count_pcre_token_type_s_w_b39cfeca90a7fdce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::space_run(args = (8usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::alternating(args = (10usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b39cfeca90a7fdce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b39cfeca90a7fdce)]
    fn native_b39cfeca90a7fdce(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b39cfeca90a7fdce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b39cfeca90a7fdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B39CFECA90A7FDCE,
        GROUP_NAME,
        "count_rust_token_type_s_w_b39cfeca90a7fdce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b39cfeca90a7fdce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b39cfeca90a7fdce)]
    fn rust_b39cfeca90a7fdce(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b39cfeca90a7fdce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b39cfeca90a7fdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B39CFECA90A7FDCE,
        GROUP_NAME,
        "count_rust_token_type_s_w_b39cfeca90a7fdce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b39cfeca90a7fdce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b39cfeca90a7fdce)]
    fn reference_b39cfeca90a7fdce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b39cfeca90a7fdce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa4ae50e7e4cd196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA4AE50E7E4CD196,
        GROUP_NAME,
        "count_pcre_172_1_6_9_aa4ae50e7e4cd196"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa4ae50e7e4cd196)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa4ae50e7e4cd196)]
    fn native_aa4ae50e7e4cd196(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa4ae50e7e4cd196"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa4ae50e7e4cd196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA4AE50E7E4CD196,
        GROUP_NAME,
        "count_rust_172_1_6_9_aa4ae50e7e4cd196"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa4ae50e7e4cd196)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa4ae50e7e4cd196)]
    fn rust_aa4ae50e7e4cd196(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa4ae50e7e4cd196"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa4ae50e7e4cd196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA4AE50E7E4CD196,
        GROUP_NAME,
        "count_rust_172_1_6_9_aa4ae50e7e4cd196"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa4ae50e7e4cd196)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa4ae50e7e4cd196)]
    fn reference_aa4ae50e7e4cd196(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa4ae50e7e4cd196"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffb6a1c826e5bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFB6A1C826E5BF3B,
        GROUP_NAME,
        "count_pcre_image_ffb6a1c826e5bf3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffb6a1c826e5bf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffb6a1c826e5bf3b)]
    fn native_ffb6a1c826e5bf3b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffb6a1c826e5bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffb6a1c826e5bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFB6A1C826E5BF3B, GROUP_NAME, "count_rust_image_ffb6a1c826e5bf3b")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffb6a1c826e5bf3b)]
    fn rust_ffb6a1c826e5bf3b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffb6a1c826e5bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffb6a1c826e5bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFB6A1C826E5BF3B,
        GROUP_NAME,
        "count_rust_image_ffb6a1c826e5bf3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffb6a1c826e5bf3b)]
    fn reference_ffb6a1c826e5bf3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffb6a1c826e5bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f082ce94b93d6762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F082CE94B93D6762, GROUP_NAME, "count_pcre_d_f082ce94b93d6762")]
    #[bench::empty(args = (0usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::space_run(args = (8usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::alternating(args = (10usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f082ce94b93d6762)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f082ce94b93d6762)]
    fn native_f082ce94b93d6762(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f082ce94b93d6762"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f082ce94b93d6762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F082CE94B93D6762, GROUP_NAME, "count_rust_d_f082ce94b93d6762")]
    #[bench::empty(args = (0usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f082ce94b93d6762)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f082ce94b93d6762)]
    fn rust_f082ce94b93d6762(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f082ce94b93d6762"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f082ce94b93d6762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F082CE94B93D6762,
        GROUP_NAME,
        "count_rust_d_f082ce94b93d6762"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f082ce94b93d6762)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f082ce94b93d6762)]
    fn reference_f082ce94b93d6762(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f082ce94b93d6762"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cecbc3b4d53432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CECBC3B4D53432D,
        GROUP_NAME,
        "count_pcre_widgetfunnels_funnelreportta_7cecbc3b4d53432d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cecbc3b4d53432d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cecbc3b4d53432d)]
    fn native_7cecbc3b4d53432d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cecbc3b4d53432d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cecbc3b4d53432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CECBC3B4D53432D,
        GROUP_NAME,
        "count_rust_widgetfunnels_funnelreportta_7cecbc3b4d53432d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cecbc3b4d53432d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cecbc3b4d53432d)]
    fn rust_7cecbc3b4d53432d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cecbc3b4d53432d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cecbc3b4d53432d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CECBC3B4D53432D,
        GROUP_NAME,
        "count_rust_widgetfunnels_funnelreportta_7cecbc3b4d53432d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cecbc3b4d53432d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cecbc3b4d53432d)]
    fn reference_7cecbc3b4d53432d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cecbc3b4d53432d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5be09df3a3913e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5BE09DF3A3913E6,
        GROUP_NAME,
        "count_pcre_i_have_the_following_e5be09df3a3913e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5be09df3a3913e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5be09df3a3913e6)]
    fn native_e5be09df3a3913e6(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5be09df3a3913e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5be09df3a3913e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5BE09DF3A3913E6,
        GROUP_NAME,
        "count_rust_i_have_the_following_e5be09df3a3913e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5be09df3a3913e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5be09df3a3913e6)]
    fn rust_e5be09df3a3913e6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5be09df3a3913e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5be09df3a3913e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5BE09DF3A3913E6,
        GROUP_NAME,
        "count_rust_i_have_the_following_e5be09df3a3913e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5be09df3a3913e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5be09df3a3913e6)]
    fn reference_e5be09df3a3913e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5be09df3a3913e6"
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
                criterion::BenchmarkId::new(RUST_1E8ABF34CE9C8AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e8abf34ce9c8ac1(regime);
                    bencher.iter(|| rust_1e8abf34ce9c8ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E8ABF34CE9C8AC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e8abf34ce9c8ac1(regime);
                    bencher.iter(|| reference_1e8abf34ce9c8ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E92ED486F677195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e92ed486f677195(regime);
                    bencher.iter(|| native_3e92ed486f677195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E92ED486F677195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e92ed486f677195(regime);
                    bencher.iter(|| rust_3e92ed486f677195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E92ED486F677195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e92ed486f677195(regime);
                    bencher.iter(|| reference_3e92ed486f677195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87FD05FED6CB4D40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87fd05fed6cb4d40(regime);
                    bencher.iter(|| rust_87fd05fed6cb4d40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87FD05FED6CB4D40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87fd05fed6cb4d40(regime);
                    bencher.iter(|| reference_87fd05fed6cb4d40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E313124117F61B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e313124117f61b9(regime);
                    bencher.iter(|| rust_8e313124117f61b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E313124117F61B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e313124117f61b9(regime);
                    bencher.iter(|| reference_8e313124117f61b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E690DA2D427FCCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e690da2d427fcca(regime);
                    bencher.iter(|| native_1e690da2d427fcca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E690DA2D427FCCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e690da2d427fcca(regime);
                    bencher.iter(|| rust_1e690da2d427fcca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E690DA2D427FCCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e690da2d427fcca(regime);
                    bencher.iter(|| reference_1e690da2d427fcca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EB0E302F579D300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eb0e302f579d300(regime);
                    bencher.iter(|| rust_3eb0e302f579d300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EB0E302F579D300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eb0e302f579d300(regime);
                    bencher.iter(|| reference_3eb0e302f579d300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41DA547F3B45FF0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41da547f3b45ff0d(regime);
                    bencher.iter(|| rust_41da547f3b45ff0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41DA547F3B45FF0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41da547f3b45ff0d(regime);
                    bencher.iter(|| reference_41da547f3b45ff0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72917F0F1C71B355.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72917f0f1c71b355(regime);
                    bencher.iter(|| native_72917f0f1c71b355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72917F0F1C71B355.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72917f0f1c71b355(regime);
                    bencher.iter(|| rust_72917f0f1c71b355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72917F0F1C71B355.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72917f0f1c71b355(regime);
                    bencher.iter(|| reference_72917f0f1c71b355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC40E3823D16CD59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc40e3823d16cd59(regime);
                    bencher.iter(|| native_fc40e3823d16cd59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC40E3823D16CD59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc40e3823d16cd59(regime);
                    bencher.iter(|| rust_fc40e3823d16cd59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC40E3823D16CD59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc40e3823d16cd59(regime);
                    bencher.iter(|| reference_fc40e3823d16cd59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2E00A1F8F37CA78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2e00a1f8f37ca78(regime);
                    bencher.iter(|| native_d2e00a1f8f37ca78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2E00A1F8F37CA78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2e00a1f8f37ca78(regime);
                    bencher.iter(|| rust_d2e00a1f8f37ca78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2E00A1F8F37CA78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2e00a1f8f37ca78(regime);
                    bencher.iter(|| reference_d2e00a1f8f37ca78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23370BF4310A5F71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23370bf4310a5f71(regime);
                    bencher.iter(|| native_23370bf4310a5f71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23370BF4310A5F71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23370bf4310a5f71(regime);
                    bencher.iter(|| rust_23370bf4310a5f71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23370BF4310A5F71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23370bf4310a5f71(regime);
                    bencher.iter(|| reference_23370bf4310a5f71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDBC6E1ADED6DC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddbc6e1aded6dc0c(regime);
                    bencher.iter(|| native_ddbc6e1aded6dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDBC6E1ADED6DC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddbc6e1aded6dc0c(regime);
                    bencher.iter(|| rust_ddbc6e1aded6dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDBC6E1ADED6DC0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddbc6e1aded6dc0c(regime);
                    bencher.iter(|| reference_ddbc6e1aded6dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14099AA178CBD2B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14099aa178cbd2b3(regime);
                    bencher.iter(|| rust_14099aa178cbd2b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14099AA178CBD2B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14099aa178cbd2b3(regime);
                    bencher.iter(|| reference_14099aa178cbd2b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99AC0CA273017402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99ac0ca273017402(regime);
                    bencher.iter(|| rust_99ac0ca273017402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99AC0CA273017402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99ac0ca273017402(regime);
                    bencher.iter(|| reference_99ac0ca273017402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A59D485FF63F45EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a59d485ff63f45ec(regime);
                    bencher.iter(|| native_a59d485ff63f45ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A59D485FF63F45EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a59d485ff63f45ec(regime);
                    bencher.iter(|| rust_a59d485ff63f45ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A59D485FF63F45EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a59d485ff63f45ec(regime);
                    bencher.iter(|| reference_a59d485ff63f45ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB28801D28C7EC99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb28801d28c7ec99(regime);
                    bencher.iter(|| native_bb28801d28c7ec99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB28801D28C7EC99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb28801d28c7ec99(regime);
                    bencher.iter(|| rust_bb28801d28c7ec99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB28801D28C7EC99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb28801d28c7ec99(regime);
                    bencher.iter(|| reference_bb28801d28c7ec99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B78AB6073DACB0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b78ab6073dacb0e(regime);
                    bencher.iter(|| native_0b78ab6073dacb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B78AB6073DACB0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b78ab6073dacb0e(regime);
                    bencher.iter(|| rust_0b78ab6073dacb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B78AB6073DACB0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b78ab6073dacb0e(regime);
                    bencher.iter(|| reference_0b78ab6073dacb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B81D64311F5258B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b81d64311f5258b7(regime);
                    bencher.iter(|| native_b81d64311f5258b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B81D64311F5258B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b81d64311f5258b7(regime);
                    bencher.iter(|| rust_b81d64311f5258b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B81D64311F5258B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b81d64311f5258b7(regime);
                    bencher.iter(|| reference_b81d64311f5258b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3751D0CE51817FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3751d0ce51817ff(regime);
                    bencher.iter(|| native_e3751d0ce51817ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3751D0CE51817FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3751d0ce51817ff(regime);
                    bencher.iter(|| rust_e3751d0ce51817ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3751D0CE51817FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3751d0ce51817ff(regime);
                    bencher.iter(|| reference_e3751d0ce51817ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D29DE0A362ECBE84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d29de0a362ecbe84(regime);
                    bencher.iter(|| native_d29de0a362ecbe84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D29DE0A362ECBE84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d29de0a362ecbe84(regime);
                    bencher.iter(|| rust_d29de0a362ecbe84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D29DE0A362ECBE84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d29de0a362ecbe84(regime);
                    bencher.iter(|| reference_d29de0a362ecbe84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0508A0CBE58201FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0508a0cbe58201fb(regime);
                    bencher.iter(|| rust_0508a0cbe58201fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0508A0CBE58201FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0508a0cbe58201fb(regime);
                    bencher.iter(|| reference_0508a0cbe58201fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AD78DA2BC654C06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ad78da2bc654c06(regime);
                    bencher.iter(|| rust_7ad78da2bc654c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AD78DA2BC654C06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ad78da2bc654c06(regime);
                    bencher.iter(|| reference_7ad78da2bc654c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E6CBF88A6EE22A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e6cbf88a6ee22a1(regime);
                    bencher.iter(|| native_5e6cbf88a6ee22a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E6CBF88A6EE22A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e6cbf88a6ee22a1(regime);
                    bencher.iter(|| rust_5e6cbf88a6ee22a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E6CBF88A6EE22A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e6cbf88a6ee22a1(regime);
                    bencher.iter(|| reference_5e6cbf88a6ee22a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DF1794F67279C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6df1794f67279c7c(regime);
                    bencher.iter(|| native_6df1794f67279c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DF1794F67279C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6df1794f67279c7c(regime);
                    bencher.iter(|| rust_6df1794f67279c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DF1794F67279C7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6df1794f67279c7c(regime);
                    bencher.iter(|| reference_6df1794f67279c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31FFAEA1472380A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31ffaea1472380a4(regime);
                    bencher.iter(|| native_31ffaea1472380a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31FFAEA1472380A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31ffaea1472380a4(regime);
                    bencher.iter(|| rust_31ffaea1472380a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31FFAEA1472380A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31ffaea1472380a4(regime);
                    bencher.iter(|| reference_31ffaea1472380a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B4DC5F026B1AD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b4dc5f026b1ad4e(regime);
                    bencher.iter(|| native_3b4dc5f026b1ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B4DC5F026B1AD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b4dc5f026b1ad4e(regime);
                    bencher.iter(|| rust_3b4dc5f026b1ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B4DC5F026B1AD4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b4dc5f026b1ad4e(regime);
                    bencher.iter(|| reference_3b4dc5f026b1ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B39CFECA90A7FDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b39cfeca90a7fdce(regime);
                    bencher.iter(|| native_b39cfeca90a7fdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B39CFECA90A7FDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b39cfeca90a7fdce(regime);
                    bencher.iter(|| rust_b39cfeca90a7fdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B39CFECA90A7FDCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b39cfeca90a7fdce(regime);
                    bencher.iter(|| reference_b39cfeca90a7fdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA4AE50E7E4CD196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa4ae50e7e4cd196(regime);
                    bencher.iter(|| native_aa4ae50e7e4cd196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA4AE50E7E4CD196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa4ae50e7e4cd196(regime);
                    bencher.iter(|| rust_aa4ae50e7e4cd196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA4AE50E7E4CD196.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa4ae50e7e4cd196(regime);
                    bencher.iter(|| reference_aa4ae50e7e4cd196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFB6A1C826E5BF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffb6a1c826e5bf3b(regime);
                    bencher.iter(|| native_ffb6a1c826e5bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFB6A1C826E5BF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffb6a1c826e5bf3b(regime);
                    bencher.iter(|| rust_ffb6a1c826e5bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFB6A1C826E5BF3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffb6a1c826e5bf3b(regime);
                    bencher.iter(|| reference_ffb6a1c826e5bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F082CE94B93D6762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f082ce94b93d6762(regime);
                    bencher.iter(|| native_f082ce94b93d6762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F082CE94B93D6762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f082ce94b93d6762(regime);
                    bencher.iter(|| rust_f082ce94b93d6762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F082CE94B93D6762.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f082ce94b93d6762(regime);
                    bencher.iter(|| reference_f082ce94b93d6762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CECBC3B4D53432D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cecbc3b4d53432d(regime);
                    bencher.iter(|| native_7cecbc3b4d53432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CECBC3B4D53432D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cecbc3b4d53432d(regime);
                    bencher.iter(|| rust_7cecbc3b4d53432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CECBC3B4D53432D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cecbc3b4d53432d(regime);
                    bencher.iter(|| reference_7cecbc3b4d53432d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5BE09DF3A3913E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5be09df3a3913e6(regime);
                    bencher.iter(|| native_e5be09df3a3913e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5BE09DF3A3913E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5be09df3a3913e6(regime);
                    bencher.iter(|| rust_e5be09df3a3913e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5BE09DF3A3913E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5be09df3a3913e6(regime);
                    bencher.iter(|| reference_e5be09df3a3913e6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1E8ABF34CE9C8AC1 , REFERENCE_1E8ABF34CE9C8AC1 , NATIVE_3E92ED486F677195 , RUST_3E92ED486F677195 , REFERENCE_3E92ED486F677195 , RUST_87FD05FED6CB4D40 , REFERENCE_87FD05FED6CB4D40 , RUST_8E313124117F61B9 , REFERENCE_8E313124117F61B9 , NATIVE_1E690DA2D427FCCA , RUST_1E690DA2D427FCCA , REFERENCE_1E690DA2D427FCCA , RUST_3EB0E302F579D300 , REFERENCE_3EB0E302F579D300 , RUST_41DA547F3B45FF0D , REFERENCE_41DA547F3B45FF0D , NATIVE_72917F0F1C71B355 , RUST_72917F0F1C71B355 , REFERENCE_72917F0F1C71B355 , NATIVE_FC40E3823D16CD59 , RUST_FC40E3823D16CD59 , REFERENCE_FC40E3823D16CD59 , NATIVE_D2E00A1F8F37CA78 , RUST_D2E00A1F8F37CA78 , REFERENCE_D2E00A1F8F37CA78 , NATIVE_23370BF4310A5F71 , RUST_23370BF4310A5F71 , REFERENCE_23370BF4310A5F71 , NATIVE_DDBC6E1ADED6DC0C , RUST_DDBC6E1ADED6DC0C , REFERENCE_DDBC6E1ADED6DC0C , RUST_14099AA178CBD2B3 , REFERENCE_14099AA178CBD2B3 , RUST_99AC0CA273017402 , REFERENCE_99AC0CA273017402 , NATIVE_A59D485FF63F45EC , RUST_A59D485FF63F45EC , REFERENCE_A59D485FF63F45EC , NATIVE_BB28801D28C7EC99 , RUST_BB28801D28C7EC99 , REFERENCE_BB28801D28C7EC99 , NATIVE_0B78AB6073DACB0E , RUST_0B78AB6073DACB0E , REFERENCE_0B78AB6073DACB0E , NATIVE_B81D64311F5258B7 , RUST_B81D64311F5258B7 , REFERENCE_B81D64311F5258B7 , NATIVE_E3751D0CE51817FF , RUST_E3751D0CE51817FF , REFERENCE_E3751D0CE51817FF , NATIVE_D29DE0A362ECBE84 , RUST_D29DE0A362ECBE84 , REFERENCE_D29DE0A362ECBE84 , RUST_0508A0CBE58201FB , REFERENCE_0508A0CBE58201FB , RUST_7AD78DA2BC654C06 , REFERENCE_7AD78DA2BC654C06 , NATIVE_5E6CBF88A6EE22A1 , RUST_5E6CBF88A6EE22A1 , REFERENCE_5E6CBF88A6EE22A1 , NATIVE_6DF1794F67279C7C , RUST_6DF1794F67279C7C , REFERENCE_6DF1794F67279C7C , NATIVE_31FFAEA1472380A4 , RUST_31FFAEA1472380A4 , REFERENCE_31FFAEA1472380A4 , NATIVE_3B4DC5F026B1AD4E , RUST_3B4DC5F026B1AD4E , REFERENCE_3B4DC5F026B1AD4E , NATIVE_B39CFECA90A7FDCE , RUST_B39CFECA90A7FDCE , REFERENCE_B39CFECA90A7FDCE , NATIVE_AA4AE50E7E4CD196 , RUST_AA4AE50E7E4CD196 , REFERENCE_AA4AE50E7E4CD196 , NATIVE_FFB6A1C826E5BF3B , RUST_FFB6A1C826E5BF3B , REFERENCE_FFB6A1C826E5BF3B , NATIVE_F082CE94B93D6762 , RUST_F082CE94B93D6762 , REFERENCE_F082CE94B93D6762 , NATIVE_7CECBC3B4D53432D , RUST_7CECBC3B4D53432D , REFERENCE_7CECBC3B4D53432D , NATIVE_E5BE09DF3A3913E6 , RUST_E5BE09DF3A3913E6 , REFERENCE_E5BE09DF3A3913E6] , } , } ,);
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
