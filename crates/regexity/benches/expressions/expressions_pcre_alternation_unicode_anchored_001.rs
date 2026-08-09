//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_001";
regexity::regex!(
    Native0,
    "(Fedora|Red Hat|PCLinuxOS|Puppy|Ubuntu|Kindle|Bada|Sailfish|Lubuntu|BackTrack|Slackware|(?:Free|Open|Net|\\b)BSD)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(Fedora|Red Hat|PCLinuxOS|Puppy|Ubuntu|Kindle|Bada|Sailfish|Lubuntu|BackTrack|Slackware|(?:Free|Open|Net|\\b)BSD)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(CSimpleSpider|Cityreview Robot|CrawlDaddy|CrawlFire|Finderbots|Index crawler|Job Roboter|KiwiStatus Spider|Lijit Crawler|QuerySeekerSpider|ScollSpider|Trends Crawler|USyd-NLP-Spider|SiteCat Webbot|BotName\\/\\$BotVersion|123metaspider-Bot|1470\\.net crawler|50\\.nu|8bo Crawler Bot|Aboundex|Accoona-[A-z]{1,30}-Agent|AdsBot-Google(?:-[a-z]{1,30}|)|altavista|AppEngine-Google|archive.{0,30}\\.org_bot|archiver|Ask Jeeves|[Bb]ai[Dd]u[Ss]pider(?:-[A-Za-z]{1,30})(?:-[A-Za-z]{1,30}|)|bingbot|BingPreview|blitzbot|BlogBridge|Bloglovin|BoardReader Blog Indexer|BoardReader Favicon Fetcher|boitho.com-dc|BotSeer|BUbiNG|\\b\\w{0,30}favicon\\w{0,30}\\b|\\bYeti(?:-[a-z]{1,30}|)|Catchpoint(?: bot|)|[Cc]harlotte|Checklinks|clumboot|Comodo HTTP\\(S\\) Crawler|Comodo-Webinspector-Crawler|ConveraCrawler|CRAWL-E|CrawlConvera|Daumoa(?:-feedfetcher|)|Feed Seeker Bot|Feedbin|findlinks|Flamingo_SearchEngine|FollowSite Bot|furlbot|Genieo|gigabot|GomezAgent|gonzo1|(?:[a-zA-Z]{1,30}-|)Googlebot(?:-[a-zA-Z]{1,30}|)|GoogleOther|Google SketchUp|grub-client|gsa-crawler|heritrix|HiddenMarket|holmes|HooWWWer|htdig|ia_archiver|ICC-Crawler|Icarus6j|ichiro(?:/mobile|)|IconSurf|IlTrovatore(?:-Setaccio|)|InfuzApp|Innovazion Crawler|InternetArchive|IP2[a-z]{1,30}Bot|jbot\\b|KaloogaBot|Kraken|Kurzor|larbin|LEIA|LesnikBot|Linguee Bot|LinkAider|LinkedInBot|Lite Bot|Llaut|lycos|Mail\\.RU_Bot|masscan|masidani_bot|Mediapartners-Google|Microsoft .{0,30} Bot|mogimogi|mozDex|MJ12bot|msnbot(?:-media {0,2}|)|msrbot|Mtps Feed Aggregation System|netresearch|Netvibes|NewsGator[^/]{0,30}|^NING|Nutch[^/]{0,30}|Nymesis|ObjectsSearch|OgScrper|Orbiter|OOZBOT|PagePeeker|PagesInventory|PaxleFramework|Peeplo Screenshot Bot|PHPCrawl|PlantyNet_WebRobot|Pompos|Qwantify|Read%20Later|Reaper|RedCarpet|Retreiver|Riddler|Rival IQ|scooter|Scrapy|Scrubby|searchsight|seekbot|semanticdiscovery|SemrushBot|Simpy|SimplePie|SEOstats|SimpleRSS|SiteCon|Slackbot-LinkExpanding|Slack-ImgProxy|Slurp|snappy|Speedy Spider|Squrl Java|Stringer|TheUsefulbot|ThumbShotsBot|Thumbshots\\.ru|Tiny Tiny RSS|Twitterbot|WhatsApp|URL2PNG|Vagabondo|VoilaBot|^vortex|Votay bot|^voyager|WASALive.Bot|Web-sniffer|WebThumb|WeSEE:[A-z]{1,30}|WhatWeb|WIRE|WordPress|Wotbox|www\\.almaden\\.ibm\\.com|Xenu(?:.s|) Link Sleuth|Xerka [A-z]{1,30}Bot|yacy(?:bot|)|YahooSeeker|Yahoo! Slurp|Yandex\\w{1,30}|YodaoBot(?:-[A-z]{1,30}|)|YottaaMonitor|Yowedo|^Zao|^Zao-Crawler|ZeBot_www\\.ze\\.bz|ZooShot|ZyBorg|ArcGIS Hub Indexer|GPTBot|Google-InspectionTool)(?:[ /]v?(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(CSimpleSpider|Cityreview Robot|CrawlDaddy|CrawlFire|Finderbots|Index crawler|Job Roboter|KiwiStatus Spider|Lijit Crawler|QuerySeekerSpider|ScollSpider|Trends Crawler|USyd-NLP-Spider|SiteCat Webbot|BotName\\/\\$BotVersion|123metaspider-Bot|1470\\.net crawler|50\\.nu|8bo Crawler Bot|Aboundex|Accoona-[A-z]{1,30}-Agent|AdsBot-Google(?:-[a-z]{1,30}|)|altavista|AppEngine-Google|archive.{0,30}\\.org_bot|archiver|Ask Jeeves|[Bb]ai[Dd]u[Ss]pider(?:-[A-Za-z]{1,30})(?:-[A-Za-z]{1,30}|)|bingbot|BingPreview|blitzbot|BlogBridge|Bloglovin|BoardReader Blog Indexer|BoardReader Favicon Fetcher|boitho.com-dc|BotSeer|BUbiNG|\\b\\w{0,30}favicon\\w{0,30}\\b|\\bYeti(?:-[a-z]{1,30}|)|Catchpoint(?: bot|)|[Cc]harlotte|Checklinks|clumboot|Comodo HTTP\\(S\\) Crawler|Comodo-Webinspector-Crawler|ConveraCrawler|CRAWL-E|CrawlConvera|Daumoa(?:-feedfetcher|)|Feed Seeker Bot|Feedbin|findlinks|Flamingo_SearchEngine|FollowSite Bot|furlbot|Genieo|gigabot|GomezAgent|gonzo1|(?:[a-zA-Z]{1,30}-|)Googlebot(?:-[a-zA-Z]{1,30}|)|GoogleOther|Google SketchUp|grub-client|gsa-crawler|heritrix|HiddenMarket|holmes|HooWWWer|htdig|ia_archiver|ICC-Crawler|Icarus6j|ichiro(?:/mobile|)|IconSurf|IlTrovatore(?:-Setaccio|)|InfuzApp|Innovazion Crawler|InternetArchive|IP2[a-z]{1,30}Bot|jbot\\b|KaloogaBot|Kraken|Kurzor|larbin|LEIA|LesnikBot|Linguee Bot|LinkAider|LinkedInBot|Lite Bot|Llaut|lycos|Mail\\.RU_Bot|masscan|masidani_bot|Mediapartners-Google|Microsoft .{0,30} Bot|mogimogi|mozDex|MJ12bot|msnbot(?:-media {0,2}|)|msrbot|Mtps Feed Aggregation System|netresearch|Netvibes|NewsGator[^/]{0,30}|^NING|Nutch[^/]{0,30}|Nymesis|ObjectsSearch|OgScrper|Orbiter|OOZBOT|PagePeeker|PagesInventory|PaxleFramework|Peeplo Screenshot Bot|PHPCrawl|PlantyNet_WebRobot|Pompos|Qwantify|Read%20Later|Reaper|RedCarpet|Retreiver|Riddler|Rival IQ|scooter|Scrapy|Scrubby|searchsight|seekbot|semanticdiscovery|SemrushBot|Simpy|SimplePie|SEOstats|SimpleRSS|SiteCon|Slackbot-LinkExpanding|Slack-ImgProxy|Slurp|snappy|Speedy Spider|Squrl Java|Stringer|TheUsefulbot|ThumbShotsBot|Thumbshots\\.ru|Tiny Tiny RSS|Twitterbot|WhatsApp|URL2PNG|Vagabondo|VoilaBot|^vortex|Votay bot|^voyager|WASALive.Bot|Web-sniffer|WebThumb|WeSEE:[A-z]{1,30}|WhatWeb|WIRE|WordPress|Wotbox|www\\.almaden\\.ibm\\.com|Xenu(?:.s|) Link Sleuth|Xerka [A-z]{1,30}Bot|yacy(?:bot|)|YahooSeeker|Yahoo! Slurp|Yandex\\w{1,30}|YodaoBot(?:-[A-z]{1,30}|)|YottaaMonitor|Yowedo|^Zao|^Zao-Crawler|ZeBot_www\\.ze\\.bz|ZooShot|ZyBorg|ArcGIS Hub Indexer|GPTBot|Google-InspectionTool)(?:[ /]v?(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(\\d+-(?:autosave|revision))[\\d-]*$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(\\d+-(?:autosave|revision))[\\d-]*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([-\\d]{10}\\s[:\\d]{8})\\s(install|upgrade|remove|purge)\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^([-\\d]{10}\\s[:\\d]{8})\\s(install|upgrade|remove|purge)\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^([-\\d]{10}\\s[:\\d]{8})\\sconffile\\s(\\S+)\\s(install|keep)$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^([-\\d]{10}\\s[:\\d]{8})\\sconffile\\s(\\S+)\\s(install|keep)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(([^\\(\\)\\\\]|\\\\.)*\\)\\s*)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(([^\\(\\)\\\\]|\\\\.)*\\)\\s*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^((?:big|medium|small|tiny)?int)\\((\\d+)\\)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^((?:big|medium|small|tiny)?int)\\((\\d+)\\)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\(([^\\(\\)\\\\]|\\\\.)*)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\(([^\\(\\)\\\\]|\\\\.)*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\A(---\\s*\\n.*?\\n?)^((---|\\.\\.\\.)\\s*$\\n?)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\A(---\\s*\\n.*?\\n?)^((---|\\.\\.\\.)\\s*$\\n?)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\A(# *rubocop *: *((dis|en)able|todo) +)(.*)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\A(# *rubocop *: *((dis|en)able|todo) +)(.*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\A((?:git|ssh|https?):)//(.*@)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\A((?:git|ssh|https?):)//(.*@)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(([^\\(\\)\\\\]|\\\\.)+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(([^\\(\\)\\\\]|\\\\.)+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^((\\w|-)+):?(\\d*):?\\ .+$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^((\\w|-)+):?(\\d*):?\\ .+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^([^\\s\"']+)(\\s+|$)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^([^\\s\"']+)(\\s+|$)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^([\\dA-F]+): ((client|to|message-id|uid|resent-message-id|from)(=.*))",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^([\\dA-F]+): ((client|to|message-id|uid|resent-message-id|from)(=.*))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(.+)\\.(css|html)$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(.+)\\.(css|html)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.+)-(asc|desc)$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.+)-(asc|desc)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(.+)\\.(gif|ico|png|jpg|jpeg)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(.+)\\.(gif|ico|png|jpg|jpeg)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([0-9/]{10}) +([0-9:]{4,5}( [AP]M)?) +(<DIR>|[0-9,]+) +([^ ]{0,11}) +(.+)$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([0-9/]{10}) +([0-9:]{4,5}( [AP]M)?) +(<DIR>|[0-9,]+) +([^ ]{0,11}) +(.+)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(.*?)\\s+(asc|desc)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(.*?)\\s+(asc|desc)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(.*?)[\\\\/]*(([^/\\\\]*?)(\\.([^.\\\\/]+?)|))[\\\\/.]*$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(.*?)[\\\\/]*(([^/\\\\]*?)(\\.([^.\\\\/]+?)|))[\\\\/.]*$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(.*?)(?i:\\s+as|)\\s+([^ ]+)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(.*?)(?i:\\s+as|)\\s+([^ ]+)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(.*?)(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(.*?)(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.*?)(?:\\s+AS\\s+|\\s+)(\\w+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.*?)(?:\\s+AS\\s+|\\s+)(\\w+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(\\s*)([0-9]+\\.|-|\\*|\\+) ", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(\\s*)([0-9]+\\.|-|\\*|\\+) ", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(.*)\\.example\\.codecity\\.(academy|games)$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(.*)\\.example\\.codecity\\.(academy|games)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(.{0,200})/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(.{0,200})/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(.{0,200})-iPhone/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(.{0,200})-iPhone/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(.{0,200})-iPad\\/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(.{0,200})-iPad\\/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(DROP)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(DROP)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(foobar)\\S{1,10}/(\\d+)\\.(\\d+|)\\.?([\\da-z]+|)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(foobar)\\S{1,10}/(\\d+)\\.(\\d+|)\\.?([\\da-z]+|)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(Clementine)\\S{1,10} (\\d+)\\.(\\d+|)\\.?(\\d+|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(Clementine)\\S{1,10} (\\d+)\\.(\\d+|)\\.?(\\d+|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1941usize,
        id: "14d38880e5f32de4",
        pattern: "(Fedora|Red Hat|PCLinuxOS|Puppy|Ubuntu|Kindle|Bada|Sailfish|Lubuntu|BackTrack|Slackware|(?:Free|Open|Net|\\b)BSD)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1883usize,
        id: "6fb1c3822fb6a4c3",
        pattern: "(CSimpleSpider|Cityreview Robot|CrawlDaddy|CrawlFire|Finderbots|Index crawler|Job Roboter|KiwiStatus Spider|Lijit Crawler|QuerySeekerSpider|ScollSpider|Trends Crawler|USyd-NLP-Spider|SiteCat Webbot|BotName\\/\\$BotVersion|123metaspider-Bot|1470\\.net crawler|50\\.nu|8bo Crawler Bot|Aboundex|Accoona-[A-z]{1,30}-Agent|AdsBot-Google(?:-[a-z]{1,30}|)|altavista|AppEngine-Google|archive.{0,30}\\.org_bot|archiver|Ask Jeeves|[Bb]ai[Dd]u[Ss]pider(?:-[A-Za-z]{1,30})(?:-[A-Za-z]{1,30}|)|bingbot|BingPreview|blitzbot|BlogBridge|Bloglovin|BoardReader Blog Indexer|BoardReader Favicon Fetcher|boitho.com-dc|BotSeer|BUbiNG|\\b\\w{0,30}favicon\\w{0,30}\\b|\\bYeti(?:-[a-z]{1,30}|)|Catchpoint(?: bot|)|[Cc]harlotte|Checklinks|clumboot|Comodo HTTP\\(S\\) Crawler|Comodo-Webinspector-Crawler|ConveraCrawler|CRAWL-E|CrawlConvera|Daumoa(?:-feedfetcher|)|Feed Seeker Bot|Feedbin|findlinks|Flamingo_SearchEngine|FollowSite Bot|furlbot|Genieo|gigabot|GomezAgent|gonzo1|(?:[a-zA-Z]{1,30}-|)Googlebot(?:-[a-zA-Z]{1,30}|)|GoogleOther|Google SketchUp|grub-client|gsa-crawler|heritrix|HiddenMarket|holmes|HooWWWer|htdig|ia_archiver|ICC-Crawler|Icarus6j|ichiro(?:/mobile|)|IconSurf|IlTrovatore(?:-Setaccio|)|InfuzApp|Innovazion Crawler|InternetArchive|IP2[a-z]{1,30}Bot|jbot\\b|KaloogaBot|Kraken|Kurzor|larbin|LEIA|LesnikBot|Linguee Bot|LinkAider|LinkedInBot|Lite Bot|Llaut|lycos|Mail\\.RU_Bot|masscan|masidani_bot|Mediapartners-Google|Microsoft .{0,30} Bot|mogimogi|mozDex|MJ12bot|msnbot(?:-media {0,2}|)|msrbot|Mtps Feed Aggregation System|netresearch|Netvibes|NewsGator[^/]{0,30}|^NING|Nutch[^/]{0,30}|Nymesis|ObjectsSearch|OgScrper|Orbiter|OOZBOT|PagePeeker|PagesInventory|PaxleFramework|Peeplo Screenshot Bot|PHPCrawl|PlantyNet_WebRobot|Pompos|Qwantify|Read%20Later|Reaper|RedCarpet|Retreiver|Riddler|Rival IQ|scooter|Scrapy|Scrubby|searchsight|seekbot|semanticdiscovery|SemrushBot|Simpy|SimplePie|SEOstats|SimpleRSS|SiteCon|Slackbot-LinkExpanding|Slack-ImgProxy|Slurp|snappy|Speedy Spider|Squrl Java|Stringer|TheUsefulbot|ThumbShotsBot|Thumbshots\\.ru|Tiny Tiny RSS|Twitterbot|WhatsApp|URL2PNG|Vagabondo|VoilaBot|^vortex|Votay bot|^voyager|WASALive.Bot|Web-sniffer|WebThumb|WeSEE:[A-z]{1,30}|WhatWeb|WIRE|WordPress|Wotbox|www\\.almaden\\.ibm\\.com|Xenu(?:.s|) Link Sleuth|Xerka [A-z]{1,30}Bot|yacy(?:bot|)|YahooSeeker|Yahoo! Slurp|Yandex\\w{1,30}|YodaoBot(?:-[A-z]{1,30}|)|YottaaMonitor|Yowedo|^Zao|^Zao-Crawler|ZeBot_www\\.ze\\.bz|ZooShot|ZyBorg|ArcGIS Hub Indexer|GPTBot|Google-InspectionTool)(?:[ /]v?(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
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
        index: 9983usize,
        id: "977657839d627992",
        pattern: "^(\\d+-(?:autosave|revision))[\\d-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/revision.php",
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
        index: 9637usize,
        id: "72b6e168b40af2ff",
        pattern: "^([-\\d]{10}\\s[:\\d]{8})\\s(install|upgrade|remove|purge)\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_dpkg.c",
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
        index: 9638usize,
        id: "0bac5aa5fab6e3a8",
        pattern: "^([-\\d]{10}\\s[:\\d]{8})\\sconffile\\s(\\S+)\\s(install|keep)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_dpkg.c",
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
        index: 8807usize,
        id: "6a236b0975ccd6fc",
        pattern: "^(([^\\(\\)\\\\]|\\\\.)*\\)\\s*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 8779usize,
        id: "b53180d35a4b9e93",
        pattern: "^((?:big|medium|small|tiny)?int)\\((\\d+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Adapter/Pdo/Mysql.php",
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
        index: 9881usize,
        id: "727127034e551666",
        pattern: "^(\\(([^\\(\\)\\\\]|\\\\.)*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 6977usize,
        id: "540310221a625dee",
        pattern: "\\A(---\\s*\\n.*?\\n?)^((---|\\.\\.\\.)\\s*$\\n?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/document.rb",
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
        index: 6970usize,
        id: "159d48e1b3c1f74f",
        pattern: "\\A(# *rubocop *: *((dis|en)able|todo) +)(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/migration/department_name.rb",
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
        index: 6975usize,
        id: "594462cc9a39a280",
        pattern: "\\A((?:git|ssh|https?):)//(.*@)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/url_sanitizer.rb",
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
        index: 8808usize,
        id: "f7ce2a0af2b836cf",
        pattern: "^(([^\\(\\)\\\\]|\\\\.)+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 8816usize,
        id: "8c71ffadb0e7fef2",
        pattern: "^((\\w|-)+):?(\\d*):?\\ .+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/ifconfig.rb",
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
        index: 9808usize,
        id: "19a6659ad340b1bc",
        pattern: "^([^\\s\"']+)(\\s+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 9724usize,
        id: "bb04ccbc86378e9f",
        pattern: "^([\\dA-F]+): ((client|to|message-id|uid|resent-message-id|from)(=.*))",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_postfix.c",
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
        index: 8918usize,
        id: "42f1fe6605815992",
        pattern: "^(.+)\\.(css|html)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/bin/updatecss.sh",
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
        index: 8910usize,
        id: "b36aff977f654a89",
        pattern: "^(.+)-(asc|desc)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Datasource/Paging/NumericPaginator.php",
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
        index: 8919usize,
        id: "0944d18e85385cd5",
        pattern: "^(.+)\\.(gif|ico|png|jpg|jpeg)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/bin/updatecss.sh",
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
        index: 9650usize,
        id: "802ca610d05f49d4",
        pattern: "^([0-9/]{10}) +([0-9:]{4,5}( [AP]M)?) +(<DIR>|[0-9,]+) +([^ ]{0,11}) +(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.php",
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
        index: 8895usize,
        id: "c107a9baa010c042",
        pattern: "^(.*?)\\s+(asc|desc)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/QueryTrait.php",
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
        index: 8890usize,
        id: "00bc5ef082b60e02",
        pattern: "^(.*?)[\\\\/]*(([^/\\\\]*?)(\\.([^.\\\\/]+?)|))[\\\\/.]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 8882usize,
        id: "bd1f30d3efa8922e",
        pattern: "^(.*?)(?i:\\s+as|)\\s+([^ ]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/QueryBuilder.php",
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
        index: 8881usize,
        id: "8765a93502576331",
        pattern: "^(.*?)(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/Query.php",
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
        index: 8880usize,
        id: "7167eddfd0b0b8e2",
        pattern: "^(.*?)(?:\\s+AS\\s+|\\s+)(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/ActiveQuery.php",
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
        index: 10034usize,
        id: "2e0a0433cc728daf",
        pattern: "^(\\s*)([0-9]+\\.|-|\\*|\\+) ",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
        index: 8865usize,
        id: "8a7c0cf33cede2dc",
        pattern: "^(.*)\\.example\\.codecity\\.(academy|games)$",
        engine: "NGINX PCRE",
        url: "https://github.com/google/CodeCity/blob/fa1bd2734b806559ffaf86ed765a7446bfccec3a/etc/cc-subdomain.conf",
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
        index: 8961usize,
        id: "56de144db859a32c",
        pattern: "^(.{0,200})/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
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
        index: 8960usize,
        id: "bfaee0f5cd1715da",
        pattern: "^(.{0,200})-iPhone/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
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
        index: 8959usize,
        id: "d327ab201cfa4921",
        pattern: "^(.{0,200})-iPad\\/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|) CFNetwork",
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
        index: 9543usize,
        id: "d5ebf25970c287e1",
        pattern: "^(DROP)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Controllers/Import/ImportController.php",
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
        index: 10143usize,
        id: "487b4dc88692be06",
        pattern: "^(foobar)\\S{1,10}/(\\d+)\\.(\\d+|)\\.?([\\da-z]+|)",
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
        index: 9538usize,
        id: "7092f2ea0575d7a0",
        pattern: "^(Clementine)\\S{1,10} (\\d+)\\.(\\d+|)\\.?(\\d+|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_native_14d38880e5f32de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14D38880E5F32DE4,
        GROUP_NAME,
        "count_pcre_fedora_red_hat_pclinuxos_14d38880e5f32de4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::space_run(args = (8usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::alternating(args = (10usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14d38880e5f32de4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14d38880e5f32de4)]
    fn native_14d38880e5f32de4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14d38880e5f32de4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14d38880e5f32de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14D38880E5F32DE4,
        GROUP_NAME,
        "count_rust_fedora_red_hat_pclinuxos_14d38880e5f32de4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14d38880e5f32de4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14d38880e5f32de4)]
    fn rust_14d38880e5f32de4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14d38880e5f32de4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14d38880e5f32de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14D38880E5F32DE4,
        GROUP_NAME,
        "count_rust_fedora_red_hat_pclinuxos_14d38880e5f32de4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14d38880e5f32de4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14d38880e5f32de4)]
    fn reference_14d38880e5f32de4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14d38880e5f32de4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fb1c3822fb6a4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FB1C3822FB6A4C3,
        GROUP_NAME,
        "count_pcre_csimplespider_cityreview_rob_6fb1c3822fb6a4c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fb1c3822fb6a4c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fb1c3822fb6a4c3)]
    fn native_6fb1c3822fb6a4c3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fb1c3822fb6a4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fb1c3822fb6a4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FB1C3822FB6A4C3,
        GROUP_NAME,
        "count_rust_csimplespider_cityreview_rob_6fb1c3822fb6a4c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fb1c3822fb6a4c3)]
    fn rust_6fb1c3822fb6a4c3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fb1c3822fb6a4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fb1c3822fb6a4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FB1C3822FB6A4C3,
        GROUP_NAME,
        "count_rust_csimplespider_cityreview_rob_6fb1c3822fb6a4c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fb1c3822fb6a4c3)]
    fn reference_6fb1c3822fb6a4c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fb1c3822fb6a4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_977657839d627992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_977657839D627992,
        GROUP_NAME,
        "count_pcre_d_autosave_revision_d_977657839d627992"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_977657839d627992)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_977657839d627992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_977657839d627992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_977657839d627992)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_977657839d627992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_977657839d627992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_977657839d627992)]
    #[bench::zero_run(args = (7usize), setup = setup_native_977657839d627992)]
    #[bench::space_run(args = (8usize), setup = setup_native_977657839d627992)]
    #[bench::newline_run(args = (9usize), setup = setup_native_977657839d627992)]
    #[bench::alternating(args = (10usize), setup = setup_native_977657839d627992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_977657839d627992)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_977657839d627992)]
    fn native_977657839d627992(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_977657839d627992"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_977657839d627992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_977657839D627992,
        GROUP_NAME,
        "count_rust_d_autosave_revision_d_977657839d627992"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_977657839d627992)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_977657839d627992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_977657839d627992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_977657839d627992)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_977657839d627992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_977657839d627992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_977657839d627992)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_977657839d627992)]
    #[bench::space_run(args = (8usize), setup = setup_rust_977657839d627992)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_977657839d627992)]
    #[bench::alternating(args = (10usize), setup = setup_rust_977657839d627992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_977657839d627992)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_977657839d627992)]
    fn rust_977657839d627992(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_977657839d627992"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_977657839d627992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_977657839D627992,
        GROUP_NAME,
        "count_rust_d_autosave_revision_d_977657839d627992"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_977657839d627992)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_977657839d627992)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_977657839d627992)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_977657839d627992)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_977657839d627992)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_977657839d627992)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_977657839d627992)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_977657839d627992)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_977657839d627992)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_977657839d627992)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_977657839d627992)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_977657839d627992)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_977657839d627992)]
    fn reference_977657839d627992(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_977657839d627992"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72b6e168b40af2ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72B6E168B40AF2FF,
        GROUP_NAME,
        "count_pcre_d_10_s_d_72b6e168b40af2ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72b6e168b40af2ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72b6e168b40af2ff)]
    fn native_72b6e168b40af2ff(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72b6e168b40af2ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72b6e168b40af2ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72B6E168B40AF2FF,
        GROUP_NAME,
        "count_rust_d_10_s_d_72b6e168b40af2ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72b6e168b40af2ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72b6e168b40af2ff)]
    fn rust_72b6e168b40af2ff(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72b6e168b40af2ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72b6e168b40af2ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72B6E168B40AF2FF,
        GROUP_NAME,
        "count_rust_d_10_s_d_72b6e168b40af2ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72b6e168b40af2ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72b6e168b40af2ff)]
    fn reference_72b6e168b40af2ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72b6e168b40af2ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bac5aa5fab6e3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BAC5AA5FAB6E3A8,
        GROUP_NAME,
        "count_pcre_d_10_s_d_0bac5aa5fab6e3a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bac5aa5fab6e3a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bac5aa5fab6e3a8)]
    fn native_0bac5aa5fab6e3a8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bac5aa5fab6e3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bac5aa5fab6e3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BAC5AA5FAB6E3A8,
        GROUP_NAME,
        "count_rust_d_10_s_d_0bac5aa5fab6e3a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bac5aa5fab6e3a8)]
    fn rust_0bac5aa5fab6e3a8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bac5aa5fab6e3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bac5aa5fab6e3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BAC5AA5FAB6E3A8,
        GROUP_NAME,
        "count_rust_d_10_s_d_0bac5aa5fab6e3a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bac5aa5fab6e3a8)]
    fn reference_0bac5aa5fab6e3a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bac5aa5fab6e3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a236b0975ccd6fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A236B0975CCD6FC, GROUP_NAME, "count_rust_s_6a236b0975ccd6fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a236b0975ccd6fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a236b0975ccd6fc)]
    fn rust_6a236b0975ccd6fc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a236b0975ccd6fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a236b0975ccd6fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A236B0975CCD6FC,
        GROUP_NAME,
        "count_rust_s_6a236b0975ccd6fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a236b0975ccd6fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a236b0975ccd6fc)]
    fn reference_6a236b0975ccd6fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a236b0975ccd6fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b53180d35a4b9e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B53180D35A4B9E93,
        GROUP_NAME,
        "count_pcre_big_medium_small_tiny_b53180d35a4b9e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::space_run(args = (8usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::alternating(args = (10usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b53180d35a4b9e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b53180d35a4b9e93)]
    fn native_b53180d35a4b9e93(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b53180d35a4b9e93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b53180d35a4b9e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B53180D35A4B9E93,
        GROUP_NAME,
        "count_rust_big_medium_small_tiny_b53180d35a4b9e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b53180d35a4b9e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b53180d35a4b9e93)]
    fn rust_b53180d35a4b9e93(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b53180d35a4b9e93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b53180d35a4b9e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B53180D35A4B9E93,
        GROUP_NAME,
        "count_rust_big_medium_small_tiny_b53180d35a4b9e93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b53180d35a4b9e93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b53180d35a4b9e93)]
    fn reference_b53180d35a4b9e93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b53180d35a4b9e93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_727127034e551666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_727127034E551666,
        GROUP_NAME,
        "count_rust_pattern_727127034e551666"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_727127034e551666)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_727127034e551666)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_727127034e551666)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_727127034e551666)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_727127034e551666)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_727127034e551666)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_727127034e551666)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_727127034e551666)]
    #[bench::space_run(args = (8usize), setup = setup_rust_727127034e551666)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_727127034e551666)]
    #[bench::alternating(args = (10usize), setup = setup_rust_727127034e551666)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_727127034e551666)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_727127034e551666)]
    fn rust_727127034e551666(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_727127034e551666"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_727127034e551666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_727127034E551666,
        GROUP_NAME,
        "count_rust_pattern_727127034e551666"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_727127034e551666)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_727127034e551666)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_727127034e551666)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_727127034e551666)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_727127034e551666)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_727127034e551666)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_727127034e551666)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_727127034e551666)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_727127034e551666)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_727127034e551666)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_727127034e551666)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_727127034e551666)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_727127034e551666)]
    fn reference_727127034e551666(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_727127034e551666"
        );
        std::hint::black_box(result)
    }
    fn setup_native_540310221a625dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_540310221A625DEE,
        GROUP_NAME,
        "count_pcre_a_s_n_n_540310221a625dee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_540310221a625dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_540310221a625dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_540310221a625dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_540310221a625dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_540310221a625dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_540310221a625dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_540310221a625dee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_540310221a625dee)]
    #[bench::space_run(args = (8usize), setup = setup_native_540310221a625dee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_540310221a625dee)]
    #[bench::alternating(args = (10usize), setup = setup_native_540310221a625dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_540310221a625dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_540310221a625dee)]
    fn native_540310221a625dee(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_540310221a625dee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_540310221a625dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_540310221A625DEE,
        GROUP_NAME,
        "count_rust_a_s_n_n_540310221a625dee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_540310221a625dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_540310221a625dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_540310221a625dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_540310221a625dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_540310221a625dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_540310221a625dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_540310221a625dee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_540310221a625dee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_540310221a625dee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_540310221a625dee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_540310221a625dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_540310221a625dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_540310221a625dee)]
    fn rust_540310221a625dee(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_540310221a625dee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_540310221a625dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_540310221A625DEE,
        GROUP_NAME,
        "count_rust_a_s_n_n_540310221a625dee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_540310221a625dee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_540310221a625dee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_540310221a625dee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_540310221a625dee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_540310221a625dee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_540310221a625dee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_540310221a625dee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_540310221a625dee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_540310221a625dee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_540310221a625dee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_540310221a625dee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_540310221a625dee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_540310221a625dee)]
    fn reference_540310221a625dee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_540310221a625dee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_159d48e1b3c1f74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_159D48E1B3C1F74F,
        GROUP_NAME,
        "count_rust_a_rubocop_dis_en_159d48e1b3c1f74f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_159d48e1b3c1f74f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_159d48e1b3c1f74f)]
    fn rust_159d48e1b3c1f74f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_159d48e1b3c1f74f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_159d48e1b3c1f74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_159D48E1B3C1F74F,
        GROUP_NAME,
        "count_rust_a_rubocop_dis_en_159d48e1b3c1f74f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_159d48e1b3c1f74f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_159d48e1b3c1f74f)]
    fn reference_159d48e1b3c1f74f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_159d48e1b3c1f74f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_594462cc9a39a280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_594462CC9A39A280,
        GROUP_NAME,
        "count_rust_a_git_ssh_https_594462cc9a39a280"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::space_run(args = (8usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::alternating(args = (10usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_594462cc9a39a280)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_594462cc9a39a280)]
    fn rust_594462cc9a39a280(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_594462cc9a39a280"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_594462cc9a39a280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_594462CC9A39A280,
        GROUP_NAME,
        "count_rust_a_git_ssh_https_594462cc9a39a280"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_594462cc9a39a280)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_594462cc9a39a280)]
    fn reference_594462cc9a39a280(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_594462cc9a39a280"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7ce2a0af2b836cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7CE2A0AF2B836CF,
        GROUP_NAME,
        "count_rust_pattern_f7ce2a0af2b836cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7ce2a0af2b836cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7ce2a0af2b836cf)]
    fn rust_f7ce2a0af2b836cf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7ce2a0af2b836cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7ce2a0af2b836cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7CE2A0AF2B836CF,
        GROUP_NAME,
        "count_rust_pattern_f7ce2a0af2b836cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7ce2a0af2b836cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7ce2a0af2b836cf)]
    fn reference_f7ce2a0af2b836cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7ce2a0af2b836cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c71ffadb0e7fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8C71FFADB0E7FEF2, GROUP_NAME, "count_pcre_w_d_8c71ffadb0e7fef2")]
    #[bench::empty(args = (0usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c71ffadb0e7fef2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c71ffadb0e7fef2)]
    fn native_8c71ffadb0e7fef2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c71ffadb0e7fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c71ffadb0e7fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C71FFADB0E7FEF2, GROUP_NAME, "count_rust_w_d_8c71ffadb0e7fef2")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c71ffadb0e7fef2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c71ffadb0e7fef2)]
    fn rust_8c71ffadb0e7fef2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c71ffadb0e7fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c71ffadb0e7fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C71FFADB0E7FEF2,
        GROUP_NAME,
        "count_rust_w_d_8c71ffadb0e7fef2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c71ffadb0e7fef2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c71ffadb0e7fef2)]
    fn reference_8c71ffadb0e7fef2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c71ffadb0e7fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19a6659ad340b1bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_19A6659AD340B1BC, GROUP_NAME, "count_pcre_s_s_19a6659ad340b1bc")]
    #[bench::empty(args = (0usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19a6659ad340b1bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19a6659ad340b1bc)]
    fn native_19a6659ad340b1bc(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19a6659ad340b1bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19a6659ad340b1bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_19A6659AD340B1BC, GROUP_NAME, "count_rust_s_s_19a6659ad340b1bc")]
    #[bench::empty(args = (0usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19a6659ad340b1bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19a6659ad340b1bc)]
    fn rust_19a6659ad340b1bc(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19a6659ad340b1bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19a6659ad340b1bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19A6659AD340B1BC,
        GROUP_NAME,
        "count_rust_s_s_19a6659ad340b1bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19a6659ad340b1bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19a6659ad340b1bc)]
    fn reference_19a6659ad340b1bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19a6659ad340b1bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb04ccbc86378e9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB04CCBC86378E9F,
        GROUP_NAME,
        "count_pcre_da_f_client_to_bb04ccbc86378e9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb04ccbc86378e9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb04ccbc86378e9f)]
    fn native_bb04ccbc86378e9f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb04ccbc86378e9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb04ccbc86378e9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB04CCBC86378E9F,
        GROUP_NAME,
        "count_rust_da_f_client_to_bb04ccbc86378e9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb04ccbc86378e9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb04ccbc86378e9f)]
    fn rust_bb04ccbc86378e9f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb04ccbc86378e9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb04ccbc86378e9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB04CCBC86378E9F,
        GROUP_NAME,
        "count_rust_da_f_client_to_bb04ccbc86378e9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb04ccbc86378e9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb04ccbc86378e9f)]
    fn reference_bb04ccbc86378e9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb04ccbc86378e9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42f1fe6605815992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42F1FE6605815992,
        GROUP_NAME,
        "count_pcre_css_html_42f1fe6605815992"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42f1fe6605815992)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42f1fe6605815992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42f1fe6605815992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42f1fe6605815992)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42f1fe6605815992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42f1fe6605815992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42f1fe6605815992)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42f1fe6605815992)]
    #[bench::space_run(args = (8usize), setup = setup_native_42f1fe6605815992)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42f1fe6605815992)]
    #[bench::alternating(args = (10usize), setup = setup_native_42f1fe6605815992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42f1fe6605815992)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42f1fe6605815992)]
    fn native_42f1fe6605815992(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42f1fe6605815992"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42f1fe6605815992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42F1FE6605815992,
        GROUP_NAME,
        "count_rust_css_html_42f1fe6605815992"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42f1fe6605815992)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42f1fe6605815992)]
    fn rust_42f1fe6605815992(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42f1fe6605815992"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42f1fe6605815992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42F1FE6605815992,
        GROUP_NAME,
        "count_rust_css_html_42f1fe6605815992"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42f1fe6605815992)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42f1fe6605815992)]
    fn reference_42f1fe6605815992(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42f1fe6605815992"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b36aff977f654a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B36AFF977F654A89,
        GROUP_NAME,
        "count_pcre_asc_desc_b36aff977f654a89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b36aff977f654a89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b36aff977f654a89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b36aff977f654a89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b36aff977f654a89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b36aff977f654a89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b36aff977f654a89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b36aff977f654a89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b36aff977f654a89)]
    #[bench::space_run(args = (8usize), setup = setup_native_b36aff977f654a89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b36aff977f654a89)]
    #[bench::alternating(args = (10usize), setup = setup_native_b36aff977f654a89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b36aff977f654a89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b36aff977f654a89)]
    fn native_b36aff977f654a89(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b36aff977f654a89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b36aff977f654a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B36AFF977F654A89,
        GROUP_NAME,
        "count_rust_asc_desc_b36aff977f654a89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b36aff977f654a89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b36aff977f654a89)]
    fn rust_b36aff977f654a89(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b36aff977f654a89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b36aff977f654a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B36AFF977F654A89,
        GROUP_NAME,
        "count_rust_asc_desc_b36aff977f654a89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b36aff977f654a89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b36aff977f654a89)]
    fn reference_b36aff977f654a89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b36aff977f654a89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0944d18e85385cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0944D18E85385CD5,
        GROUP_NAME,
        "count_pcre_gif_ico_png_jpg_0944d18e85385cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0944d18e85385cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0944d18e85385cd5)]
    fn native_0944d18e85385cd5(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0944d18e85385cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0944d18e85385cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0944D18E85385CD5,
        GROUP_NAME,
        "count_rust_gif_ico_png_jpg_0944d18e85385cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0944d18e85385cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0944d18e85385cd5)]
    fn rust_0944d18e85385cd5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0944d18e85385cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0944d18e85385cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0944D18E85385CD5,
        GROUP_NAME,
        "count_rust_gif_ico_png_jpg_0944d18e85385cd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0944d18e85385cd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0944d18e85385cd5)]
    fn reference_0944d18e85385cd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0944d18e85385cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_802ca610d05f49d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_802CA610D05F49D4,
        GROUP_NAME,
        "count_pcre_0_9_10_0_802ca610d05f49d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_802ca610d05f49d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_802ca610d05f49d4)]
    fn native_802ca610d05f49d4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_802ca610d05f49d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_802ca610d05f49d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_802CA610D05F49D4,
        GROUP_NAME,
        "count_rust_0_9_10_0_802ca610d05f49d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_802ca610d05f49d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_802ca610d05f49d4)]
    fn rust_802ca610d05f49d4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_802ca610d05f49d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_802ca610d05f49d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_802CA610D05F49D4,
        GROUP_NAME,
        "count_rust_0_9_10_0_802ca610d05f49d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_802ca610d05f49d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_802ca610d05f49d4)]
    fn reference_802ca610d05f49d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_802ca610d05f49d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c107a9baa010c042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C107A9BAA010C042,
        GROUP_NAME,
        "count_pcre_s_asc_desc_c107a9baa010c042"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c107a9baa010c042)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c107a9baa010c042)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c107a9baa010c042)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c107a9baa010c042)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c107a9baa010c042)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c107a9baa010c042)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c107a9baa010c042)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c107a9baa010c042)]
    #[bench::space_run(args = (8usize), setup = setup_native_c107a9baa010c042)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c107a9baa010c042)]
    #[bench::alternating(args = (10usize), setup = setup_native_c107a9baa010c042)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c107a9baa010c042)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c107a9baa010c042)]
    fn native_c107a9baa010c042(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c107a9baa010c042"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c107a9baa010c042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C107A9BAA010C042,
        GROUP_NAME,
        "count_rust_s_asc_desc_c107a9baa010c042"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c107a9baa010c042)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c107a9baa010c042)]
    fn rust_c107a9baa010c042(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c107a9baa010c042"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c107a9baa010c042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C107A9BAA010C042,
        GROUP_NAME,
        "count_rust_s_asc_desc_c107a9baa010c042"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c107a9baa010c042)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c107a9baa010c042)]
    fn reference_c107a9baa010c042(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c107a9baa010c042"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00bc5ef082b60e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00BC5EF082B60E02,
        GROUP_NAME,
        "count_pcre_pattern_00bc5ef082b60e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::space_run(args = (8usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::alternating(args = (10usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00bc5ef082b60e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00bc5ef082b60e02)]
    fn native_00bc5ef082b60e02(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00bc5ef082b60e02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00bc5ef082b60e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00BC5EF082B60E02,
        GROUP_NAME,
        "count_rust_pattern_00bc5ef082b60e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00bc5ef082b60e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00bc5ef082b60e02)]
    fn rust_00bc5ef082b60e02(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00bc5ef082b60e02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00bc5ef082b60e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00BC5EF082B60E02,
        GROUP_NAME,
        "count_rust_pattern_00bc5ef082b60e02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00bc5ef082b60e02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00bc5ef082b60e02)]
    fn reference_00bc5ef082b60e02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00bc5ef082b60e02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd1f30d3efa8922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD1F30D3EFA8922E,
        GROUP_NAME,
        "count_pcre_i_s_as_s_bd1f30d3efa8922e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd1f30d3efa8922e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd1f30d3efa8922e)]
    fn native_bd1f30d3efa8922e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd1f30d3efa8922e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd1f30d3efa8922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD1F30D3EFA8922E,
        GROUP_NAME,
        "count_rust_i_s_as_s_bd1f30d3efa8922e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd1f30d3efa8922e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd1f30d3efa8922e)]
    fn rust_bd1f30d3efa8922e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd1f30d3efa8922e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd1f30d3efa8922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD1F30D3EFA8922E,
        GROUP_NAME,
        "count_rust_i_s_as_s_bd1f30d3efa8922e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd1f30d3efa8922e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd1f30d3efa8922e)]
    fn reference_bd1f30d3efa8922e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd1f30d3efa8922e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8765a93502576331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8765A93502576331,
        GROUP_NAME,
        "count_pcre_i_s_as_s_8765a93502576331"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8765a93502576331)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8765a93502576331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8765a93502576331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8765a93502576331)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8765a93502576331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8765a93502576331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8765a93502576331)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8765a93502576331)]
    #[bench::space_run(args = (8usize), setup = setup_native_8765a93502576331)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8765a93502576331)]
    #[bench::alternating(args = (10usize), setup = setup_native_8765a93502576331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8765a93502576331)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8765a93502576331)]
    fn native_8765a93502576331(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8765a93502576331"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8765a93502576331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8765A93502576331,
        GROUP_NAME,
        "count_rust_i_s_as_s_8765a93502576331"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8765a93502576331)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8765a93502576331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8765a93502576331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8765a93502576331)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8765a93502576331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8765a93502576331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8765a93502576331)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8765a93502576331)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8765a93502576331)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8765a93502576331)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8765a93502576331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8765a93502576331)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8765a93502576331)]
    fn rust_8765a93502576331(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8765a93502576331"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8765a93502576331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8765A93502576331,
        GROUP_NAME,
        "count_rust_i_s_as_s_8765a93502576331"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8765a93502576331)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8765a93502576331)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8765a93502576331)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8765a93502576331)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8765a93502576331)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8765a93502576331)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8765a93502576331)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8765a93502576331)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8765a93502576331)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8765a93502576331)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8765a93502576331)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8765a93502576331)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8765a93502576331)]
    fn reference_8765a93502576331(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8765a93502576331"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7167eddfd0b0b8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7167EDDFD0B0B8E2,
        GROUP_NAME,
        "count_pcre_s_as_s_s_7167eddfd0b0b8e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7167eddfd0b0b8e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7167eddfd0b0b8e2)]
    fn native_7167eddfd0b0b8e2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7167eddfd0b0b8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7167eddfd0b0b8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7167EDDFD0B0B8E2,
        GROUP_NAME,
        "count_rust_s_as_s_s_7167eddfd0b0b8e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7167eddfd0b0b8e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7167eddfd0b0b8e2)]
    fn rust_7167eddfd0b0b8e2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7167eddfd0b0b8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7167eddfd0b0b8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7167EDDFD0B0B8E2,
        GROUP_NAME,
        "count_rust_s_as_s_s_7167eddfd0b0b8e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7167eddfd0b0b8e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7167eddfd0b0b8e2)]
    fn reference_7167eddfd0b0b8e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7167eddfd0b0b8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e0a0433cc728daf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E0A0433CC728DAF,
        GROUP_NAME,
        "count_pcre_s_0_9_2e0a0433cc728daf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e0a0433cc728daf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e0a0433cc728daf)]
    fn native_2e0a0433cc728daf(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e0a0433cc728daf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e0a0433cc728daf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E0A0433CC728DAF, GROUP_NAME, "count_rust_s_0_9_2e0a0433cc728daf")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e0a0433cc728daf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e0a0433cc728daf)]
    fn rust_2e0a0433cc728daf(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e0a0433cc728daf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e0a0433cc728daf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E0A0433CC728DAF,
        GROUP_NAME,
        "count_rust_s_0_9_2e0a0433cc728daf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e0a0433cc728daf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e0a0433cc728daf)]
    fn reference_2e0a0433cc728daf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e0a0433cc728daf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a7c0cf33cede2dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A7C0CF33CEDE2DC,
        GROUP_NAME,
        "count_pcre_example_codecity_academy_gam_8a7c0cf33cede2dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a7c0cf33cede2dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a7c0cf33cede2dc)]
    fn native_8a7c0cf33cede2dc(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a7c0cf33cede2dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a7c0cf33cede2dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A7C0CF33CEDE2DC,
        GROUP_NAME,
        "count_rust_example_codecity_academy_gam_8a7c0cf33cede2dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a7c0cf33cede2dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a7c0cf33cede2dc)]
    fn rust_8a7c0cf33cede2dc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a7c0cf33cede2dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a7c0cf33cede2dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A7C0CF33CEDE2DC,
        GROUP_NAME,
        "count_rust_example_codecity_academy_gam_8a7c0cf33cede2dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a7c0cf33cede2dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a7c0cf33cede2dc)]
    fn reference_8a7c0cf33cede2dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a7c0cf33cede2dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56de144db859a32c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56DE144DB859A32C,
        GROUP_NAME,
        "count_pcre_0_200_d_d_56de144db859a32c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56de144db859a32c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56de144db859a32c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56de144db859a32c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56de144db859a32c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56de144db859a32c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56de144db859a32c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56de144db859a32c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56de144db859a32c)]
    #[bench::space_run(args = (8usize), setup = setup_native_56de144db859a32c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56de144db859a32c)]
    #[bench::alternating(args = (10usize), setup = setup_native_56de144db859a32c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56de144db859a32c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56de144db859a32c)]
    fn native_56de144db859a32c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56de144db859a32c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56de144db859a32c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56DE144DB859A32C,
        GROUP_NAME,
        "count_rust_0_200_d_d_56de144db859a32c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56de144db859a32c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56de144db859a32c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56de144db859a32c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56de144db859a32c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56de144db859a32c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56de144db859a32c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56de144db859a32c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56de144db859a32c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56de144db859a32c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56de144db859a32c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56de144db859a32c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56de144db859a32c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56de144db859a32c)]
    fn rust_56de144db859a32c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56de144db859a32c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56de144db859a32c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56DE144DB859A32C,
        GROUP_NAME,
        "count_rust_0_200_d_d_56de144db859a32c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56de144db859a32c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56de144db859a32c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56de144db859a32c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56de144db859a32c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56de144db859a32c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56de144db859a32c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56de144db859a32c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56de144db859a32c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56de144db859a32c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56de144db859a32c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56de144db859a32c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56de144db859a32c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56de144db859a32c)]
    fn reference_56de144db859a32c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56de144db859a32c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfaee0f5cd1715da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFAEE0F5CD1715DA,
        GROUP_NAME,
        "count_pcre_0_200_iphone_d_bfaee0f5cd1715da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfaee0f5cd1715da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfaee0f5cd1715da)]
    fn native_bfaee0f5cd1715da(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfaee0f5cd1715da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfaee0f5cd1715da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFAEE0F5CD1715DA,
        GROUP_NAME,
        "count_rust_0_200_iphone_d_bfaee0f5cd1715da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfaee0f5cd1715da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfaee0f5cd1715da)]
    fn rust_bfaee0f5cd1715da(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfaee0f5cd1715da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfaee0f5cd1715da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFAEE0F5CD1715DA,
        GROUP_NAME,
        "count_rust_0_200_iphone_d_bfaee0f5cd1715da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfaee0f5cd1715da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfaee0f5cd1715da)]
    fn reference_bfaee0f5cd1715da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfaee0f5cd1715da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d327ab201cfa4921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D327AB201CFA4921,
        GROUP_NAME,
        "count_pcre_0_200_ipad_d_d327ab201cfa4921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::space_run(args = (8usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::alternating(args = (10usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d327ab201cfa4921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d327ab201cfa4921)]
    fn native_d327ab201cfa4921(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d327ab201cfa4921"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d327ab201cfa4921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D327AB201CFA4921,
        GROUP_NAME,
        "count_rust_0_200_ipad_d_d327ab201cfa4921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d327ab201cfa4921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d327ab201cfa4921)]
    fn rust_d327ab201cfa4921(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d327ab201cfa4921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d327ab201cfa4921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D327AB201CFA4921,
        GROUP_NAME,
        "count_rust_0_200_ipad_d_d327ab201cfa4921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d327ab201cfa4921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d327ab201cfa4921)]
    fn reference_d327ab201cfa4921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d327ab201cfa4921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5ebf25970c287e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5EBF25970C287E1,
        GROUP_NAME,
        "count_pcre_drop_s_view_table_d5ebf25970c287e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5ebf25970c287e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5ebf25970c287e1)]
    fn native_d5ebf25970c287e1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5ebf25970c287e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5ebf25970c287e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5EBF25970C287E1,
        GROUP_NAME,
        "count_rust_drop_s_view_table_d5ebf25970c287e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5ebf25970c287e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5ebf25970c287e1)]
    fn rust_d5ebf25970c287e1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5ebf25970c287e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5ebf25970c287e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5EBF25970C287E1,
        GROUP_NAME,
        "count_rust_drop_s_view_table_d5ebf25970c287e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5ebf25970c287e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5ebf25970c287e1)]
    fn reference_d5ebf25970c287e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5ebf25970c287e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_487b4dc88692be06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_487B4DC88692BE06,
        GROUP_NAME,
        "count_pcre_foobar_s_1_10_487b4dc88692be06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_487b4dc88692be06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_487b4dc88692be06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_487b4dc88692be06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_487b4dc88692be06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_487b4dc88692be06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_487b4dc88692be06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_487b4dc88692be06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_487b4dc88692be06)]
    #[bench::space_run(args = (8usize), setup = setup_native_487b4dc88692be06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_487b4dc88692be06)]
    #[bench::alternating(args = (10usize), setup = setup_native_487b4dc88692be06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_487b4dc88692be06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_487b4dc88692be06)]
    fn native_487b4dc88692be06(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_487b4dc88692be06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_487b4dc88692be06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_487B4DC88692BE06,
        GROUP_NAME,
        "count_rust_foobar_s_1_10_487b4dc88692be06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_487b4dc88692be06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_487b4dc88692be06)]
    fn rust_487b4dc88692be06(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_487b4dc88692be06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_487b4dc88692be06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_487B4DC88692BE06,
        GROUP_NAME,
        "count_rust_foobar_s_1_10_487b4dc88692be06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_487b4dc88692be06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_487b4dc88692be06)]
    fn reference_487b4dc88692be06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_487b4dc88692be06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7092f2ea0575d7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7092F2EA0575D7A0,
        GROUP_NAME,
        "count_pcre_clementine_s_1_10_7092f2ea0575d7a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7092f2ea0575d7a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7092f2ea0575d7a0)]
    fn native_7092f2ea0575d7a0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7092f2ea0575d7a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7092f2ea0575d7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7092F2EA0575D7A0,
        GROUP_NAME,
        "count_rust_clementine_s_1_10_7092f2ea0575d7a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7092f2ea0575d7a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7092f2ea0575d7a0)]
    fn rust_7092f2ea0575d7a0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7092f2ea0575d7a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7092f2ea0575d7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7092F2EA0575D7A0,
        GROUP_NAME,
        "count_rust_clementine_s_1_10_7092f2ea0575d7a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7092f2ea0575d7a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7092f2ea0575d7a0)]
    fn reference_7092f2ea0575d7a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7092f2ea0575d7a0"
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
                criterion::BenchmarkId::new(NATIVE_14D38880E5F32DE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14d38880e5f32de4(regime);
                    bencher.iter(|| native_14d38880e5f32de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14D38880E5F32DE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14d38880e5f32de4(regime);
                    bencher.iter(|| rust_14d38880e5f32de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14D38880E5F32DE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14d38880e5f32de4(regime);
                    bencher.iter(|| reference_14d38880e5f32de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FB1C3822FB6A4C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fb1c3822fb6a4c3(regime);
                    bencher.iter(|| native_6fb1c3822fb6a4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FB1C3822FB6A4C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fb1c3822fb6a4c3(regime);
                    bencher.iter(|| rust_6fb1c3822fb6a4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FB1C3822FB6A4C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fb1c3822fb6a4c3(regime);
                    bencher.iter(|| reference_6fb1c3822fb6a4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_977657839D627992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_977657839d627992(regime);
                    bencher.iter(|| native_977657839d627992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_977657839D627992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_977657839d627992(regime);
                    bencher.iter(|| rust_977657839d627992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_977657839D627992.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_977657839d627992(regime);
                    bencher.iter(|| reference_977657839d627992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72B6E168B40AF2FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72b6e168b40af2ff(regime);
                    bencher.iter(|| native_72b6e168b40af2ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72B6E168B40AF2FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72b6e168b40af2ff(regime);
                    bencher.iter(|| rust_72b6e168b40af2ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72B6E168B40AF2FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72b6e168b40af2ff(regime);
                    bencher.iter(|| reference_72b6e168b40af2ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BAC5AA5FAB6E3A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bac5aa5fab6e3a8(regime);
                    bencher.iter(|| native_0bac5aa5fab6e3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BAC5AA5FAB6E3A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bac5aa5fab6e3a8(regime);
                    bencher.iter(|| rust_0bac5aa5fab6e3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BAC5AA5FAB6E3A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bac5aa5fab6e3a8(regime);
                    bencher.iter(|| reference_0bac5aa5fab6e3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A236B0975CCD6FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a236b0975ccd6fc(regime);
                    bencher.iter(|| rust_6a236b0975ccd6fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A236B0975CCD6FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a236b0975ccd6fc(regime);
                    bencher.iter(|| reference_6a236b0975ccd6fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B53180D35A4B9E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b53180d35a4b9e93(regime);
                    bencher.iter(|| native_b53180d35a4b9e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B53180D35A4B9E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b53180d35a4b9e93(regime);
                    bencher.iter(|| rust_b53180d35a4b9e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B53180D35A4B9E93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b53180d35a4b9e93(regime);
                    bencher.iter(|| reference_b53180d35a4b9e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_727127034E551666.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_727127034e551666(regime);
                    bencher.iter(|| rust_727127034e551666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_727127034E551666.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_727127034e551666(regime);
                    bencher.iter(|| reference_727127034e551666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_540310221A625DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_540310221a625dee(regime);
                    bencher.iter(|| native_540310221a625dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_540310221A625DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_540310221a625dee(regime);
                    bencher.iter(|| rust_540310221a625dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_540310221A625DEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_540310221a625dee(regime);
                    bencher.iter(|| reference_540310221a625dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_159D48E1B3C1F74F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_159d48e1b3c1f74f(regime);
                    bencher.iter(|| rust_159d48e1b3c1f74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_159D48E1B3C1F74F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_159d48e1b3c1f74f(regime);
                    bencher.iter(|| reference_159d48e1b3c1f74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_594462CC9A39A280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_594462cc9a39a280(regime);
                    bencher.iter(|| rust_594462cc9a39a280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_594462CC9A39A280.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_594462cc9a39a280(regime);
                    bencher.iter(|| reference_594462cc9a39a280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7CE2A0AF2B836CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7ce2a0af2b836cf(regime);
                    bencher.iter(|| rust_f7ce2a0af2b836cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7CE2A0AF2B836CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7ce2a0af2b836cf(regime);
                    bencher.iter(|| reference_f7ce2a0af2b836cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C71FFADB0E7FEF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c71ffadb0e7fef2(regime);
                    bencher.iter(|| native_8c71ffadb0e7fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C71FFADB0E7FEF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c71ffadb0e7fef2(regime);
                    bencher.iter(|| rust_8c71ffadb0e7fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C71FFADB0E7FEF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c71ffadb0e7fef2(regime);
                    bencher.iter(|| reference_8c71ffadb0e7fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19A6659AD340B1BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19a6659ad340b1bc(regime);
                    bencher.iter(|| native_19a6659ad340b1bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19A6659AD340B1BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19a6659ad340b1bc(regime);
                    bencher.iter(|| rust_19a6659ad340b1bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19A6659AD340B1BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19a6659ad340b1bc(regime);
                    bencher.iter(|| reference_19a6659ad340b1bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB04CCBC86378E9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb04ccbc86378e9f(regime);
                    bencher.iter(|| native_bb04ccbc86378e9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB04CCBC86378E9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb04ccbc86378e9f(regime);
                    bencher.iter(|| rust_bb04ccbc86378e9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB04CCBC86378E9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb04ccbc86378e9f(regime);
                    bencher.iter(|| reference_bb04ccbc86378e9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42F1FE6605815992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42f1fe6605815992(regime);
                    bencher.iter(|| native_42f1fe6605815992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42F1FE6605815992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42f1fe6605815992(regime);
                    bencher.iter(|| rust_42f1fe6605815992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42F1FE6605815992.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42f1fe6605815992(regime);
                    bencher.iter(|| reference_42f1fe6605815992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B36AFF977F654A89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b36aff977f654a89(regime);
                    bencher.iter(|| native_b36aff977f654a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B36AFF977F654A89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b36aff977f654a89(regime);
                    bencher.iter(|| rust_b36aff977f654a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B36AFF977F654A89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b36aff977f654a89(regime);
                    bencher.iter(|| reference_b36aff977f654a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0944D18E85385CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0944d18e85385cd5(regime);
                    bencher.iter(|| native_0944d18e85385cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0944D18E85385CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0944d18e85385cd5(regime);
                    bencher.iter(|| rust_0944d18e85385cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0944D18E85385CD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0944d18e85385cd5(regime);
                    bencher.iter(|| reference_0944d18e85385cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_802CA610D05F49D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_802ca610d05f49d4(regime);
                    bencher.iter(|| native_802ca610d05f49d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_802CA610D05F49D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_802ca610d05f49d4(regime);
                    bencher.iter(|| rust_802ca610d05f49d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_802CA610D05F49D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_802ca610d05f49d4(regime);
                    bencher.iter(|| reference_802ca610d05f49d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C107A9BAA010C042.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c107a9baa010c042(regime);
                    bencher.iter(|| native_c107a9baa010c042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C107A9BAA010C042.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c107a9baa010c042(regime);
                    bencher.iter(|| rust_c107a9baa010c042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C107A9BAA010C042.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c107a9baa010c042(regime);
                    bencher.iter(|| reference_c107a9baa010c042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00BC5EF082B60E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00bc5ef082b60e02(regime);
                    bencher.iter(|| native_00bc5ef082b60e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00BC5EF082B60E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00bc5ef082b60e02(regime);
                    bencher.iter(|| rust_00bc5ef082b60e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00BC5EF082B60E02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00bc5ef082b60e02(regime);
                    bencher.iter(|| reference_00bc5ef082b60e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD1F30D3EFA8922E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd1f30d3efa8922e(regime);
                    bencher.iter(|| native_bd1f30d3efa8922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD1F30D3EFA8922E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd1f30d3efa8922e(regime);
                    bencher.iter(|| rust_bd1f30d3efa8922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD1F30D3EFA8922E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd1f30d3efa8922e(regime);
                    bencher.iter(|| reference_bd1f30d3efa8922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8765A93502576331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8765a93502576331(regime);
                    bencher.iter(|| native_8765a93502576331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8765A93502576331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8765a93502576331(regime);
                    bencher.iter(|| rust_8765a93502576331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8765A93502576331.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8765a93502576331(regime);
                    bencher.iter(|| reference_8765a93502576331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7167EDDFD0B0B8E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7167eddfd0b0b8e2(regime);
                    bencher.iter(|| native_7167eddfd0b0b8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7167EDDFD0B0B8E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7167eddfd0b0b8e2(regime);
                    bencher.iter(|| rust_7167eddfd0b0b8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7167EDDFD0B0B8E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7167eddfd0b0b8e2(regime);
                    bencher.iter(|| reference_7167eddfd0b0b8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E0A0433CC728DAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e0a0433cc728daf(regime);
                    bencher.iter(|| native_2e0a0433cc728daf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E0A0433CC728DAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e0a0433cc728daf(regime);
                    bencher.iter(|| rust_2e0a0433cc728daf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E0A0433CC728DAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e0a0433cc728daf(regime);
                    bencher.iter(|| reference_2e0a0433cc728daf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A7C0CF33CEDE2DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a7c0cf33cede2dc(regime);
                    bencher.iter(|| native_8a7c0cf33cede2dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A7C0CF33CEDE2DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a7c0cf33cede2dc(regime);
                    bencher.iter(|| rust_8a7c0cf33cede2dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A7C0CF33CEDE2DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a7c0cf33cede2dc(regime);
                    bencher.iter(|| reference_8a7c0cf33cede2dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56DE144DB859A32C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56de144db859a32c(regime);
                    bencher.iter(|| native_56de144db859a32c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56DE144DB859A32C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56de144db859a32c(regime);
                    bencher.iter(|| rust_56de144db859a32c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56DE144DB859A32C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56de144db859a32c(regime);
                    bencher.iter(|| reference_56de144db859a32c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFAEE0F5CD1715DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfaee0f5cd1715da(regime);
                    bencher.iter(|| native_bfaee0f5cd1715da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFAEE0F5CD1715DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfaee0f5cd1715da(regime);
                    bencher.iter(|| rust_bfaee0f5cd1715da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFAEE0F5CD1715DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfaee0f5cd1715da(regime);
                    bencher.iter(|| reference_bfaee0f5cd1715da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D327AB201CFA4921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d327ab201cfa4921(regime);
                    bencher.iter(|| native_d327ab201cfa4921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D327AB201CFA4921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d327ab201cfa4921(regime);
                    bencher.iter(|| rust_d327ab201cfa4921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D327AB201CFA4921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d327ab201cfa4921(regime);
                    bencher.iter(|| reference_d327ab201cfa4921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5EBF25970C287E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5ebf25970c287e1(regime);
                    bencher.iter(|| native_d5ebf25970c287e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5EBF25970C287E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5ebf25970c287e1(regime);
                    bencher.iter(|| rust_d5ebf25970c287e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5EBF25970C287E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5ebf25970c287e1(regime);
                    bencher.iter(|| reference_d5ebf25970c287e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_487B4DC88692BE06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_487b4dc88692be06(regime);
                    bencher.iter(|| native_487b4dc88692be06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_487B4DC88692BE06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_487b4dc88692be06(regime);
                    bencher.iter(|| rust_487b4dc88692be06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_487B4DC88692BE06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_487b4dc88692be06(regime);
                    bencher.iter(|| reference_487b4dc88692be06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7092F2EA0575D7A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7092f2ea0575d7a0(regime);
                    bencher.iter(|| native_7092f2ea0575d7a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7092F2EA0575D7A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7092f2ea0575d7a0(regime);
                    bencher.iter(|| rust_7092f2ea0575d7a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7092F2EA0575D7A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7092f2ea0575d7a0(regime);
                    bencher.iter(|| reference_7092f2ea0575d7a0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_14D38880E5F32DE4 , RUST_14D38880E5F32DE4 , REFERENCE_14D38880E5F32DE4 , NATIVE_6FB1C3822FB6A4C3 , RUST_6FB1C3822FB6A4C3 , REFERENCE_6FB1C3822FB6A4C3 , NATIVE_977657839D627992 , RUST_977657839D627992 , REFERENCE_977657839D627992 , NATIVE_72B6E168B40AF2FF , RUST_72B6E168B40AF2FF , REFERENCE_72B6E168B40AF2FF , NATIVE_0BAC5AA5FAB6E3A8 , RUST_0BAC5AA5FAB6E3A8 , REFERENCE_0BAC5AA5FAB6E3A8 , RUST_6A236B0975CCD6FC , REFERENCE_6A236B0975CCD6FC , NATIVE_B53180D35A4B9E93 , RUST_B53180D35A4B9E93 , REFERENCE_B53180D35A4B9E93 , RUST_727127034E551666 , REFERENCE_727127034E551666 , NATIVE_540310221A625DEE , RUST_540310221A625DEE , REFERENCE_540310221A625DEE , RUST_159D48E1B3C1F74F , REFERENCE_159D48E1B3C1F74F , RUST_594462CC9A39A280 , REFERENCE_594462CC9A39A280 , RUST_F7CE2A0AF2B836CF , REFERENCE_F7CE2A0AF2B836CF , NATIVE_8C71FFADB0E7FEF2 , RUST_8C71FFADB0E7FEF2 , REFERENCE_8C71FFADB0E7FEF2 , NATIVE_19A6659AD340B1BC , RUST_19A6659AD340B1BC , REFERENCE_19A6659AD340B1BC , NATIVE_BB04CCBC86378E9F , RUST_BB04CCBC86378E9F , REFERENCE_BB04CCBC86378E9F , NATIVE_42F1FE6605815992 , RUST_42F1FE6605815992 , REFERENCE_42F1FE6605815992 , NATIVE_B36AFF977F654A89 , RUST_B36AFF977F654A89 , REFERENCE_B36AFF977F654A89 , NATIVE_0944D18E85385CD5 , RUST_0944D18E85385CD5 , REFERENCE_0944D18E85385CD5 , NATIVE_802CA610D05F49D4 , RUST_802CA610D05F49D4 , REFERENCE_802CA610D05F49D4 , NATIVE_C107A9BAA010C042 , RUST_C107A9BAA010C042 , REFERENCE_C107A9BAA010C042 , NATIVE_00BC5EF082B60E02 , RUST_00BC5EF082B60E02 , REFERENCE_00BC5EF082B60E02 , NATIVE_BD1F30D3EFA8922E , RUST_BD1F30D3EFA8922E , REFERENCE_BD1F30D3EFA8922E , NATIVE_8765A93502576331 , RUST_8765A93502576331 , REFERENCE_8765A93502576331 , NATIVE_7167EDDFD0B0B8E2 , RUST_7167EDDFD0B0B8E2 , REFERENCE_7167EDDFD0B0B8E2 , NATIVE_2E0A0433CC728DAF , RUST_2E0A0433CC728DAF , REFERENCE_2E0A0433CC728DAF , NATIVE_8A7C0CF33CEDE2DC , RUST_8A7C0CF33CEDE2DC , REFERENCE_8A7C0CF33CEDE2DC , NATIVE_56DE144DB859A32C , RUST_56DE144DB859A32C , REFERENCE_56DE144DB859A32C , NATIVE_BFAEE0F5CD1715DA , RUST_BFAEE0F5CD1715DA , REFERENCE_BFAEE0F5CD1715DA , NATIVE_D327AB201CFA4921 , RUST_D327AB201CFA4921 , REFERENCE_D327AB201CFA4921 , NATIVE_D5EBF25970C287E1 , RUST_D5EBF25970C287E1 , REFERENCE_D5EBF25970C287E1 , NATIVE_487B4DC88692BE06 , RUST_487B4DC88692BE06 , REFERENCE_487B4DC88692BE06 , NATIVE_7092F2EA0575D7A0 , RUST_7092F2EA0575D7A0 , REFERENCE_7092F2EA0575D7A0] , } , } ,);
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
