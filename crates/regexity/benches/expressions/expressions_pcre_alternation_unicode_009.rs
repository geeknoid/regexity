//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_009";
regexity::regex!(
    Native0,
    "Intel Mac OS X.+(CriOS|EdgiOS)/\\d+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Intel Mac OS X.+(CriOS|EdgiOS)/\\d+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "Gecko/\\d+ (Lightning)/(\\d+)\\.(\\d+)\\.?((?:[ab]?\\d+[a-z]*)|(?:\\d*))",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "Gecko/\\d+ (Lightning)/(\\d+)\\.(\\d+)\\.?((?:[ab]?\\d+[a-z]*)|(?:\\d*))",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "general_log_file[^&]+\\.php(\\x22|\\x27|\\s|%27|%22|%20)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "general_log_file[^&]+\\.php(\\x22|\\x27|\\s|%27|%22|%20)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "FILE \"[^\"]+\" (BINARY|MOTOROLA|AIFF|WAVE|MP3)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "FILE \"[^\"]+\" (BINARY|MOTOROLA|AIFF|WAVE|MP3)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "Auth\\|a:\\d+:\\{s:4:\"User\";a:\\d+:\\{s:2:\"id\";(?:s:\\d+:\"(\\d+)\"|i:(\\d+))",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "Auth\\|a:\\d+:\\{s:4:\"User\";a:\\d+:\\{s:2:\"id\";(?:s:\\d+:\"(\\d+)\"|i:(\\d+))",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\(Symbian; U; S60 V5; [A-z]{2}\\-[A-z]{2}; (SonyEricsson|Samsung|Nokia|LG)([^;/]{1,100}?)\\)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\(Symbian; U; S60 V5; [A-z]{2}\\-[A-z]{2}; (SonyEricsson|Samsung|Nokia|LG)([^;/]{1,100}?)\\)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Mozilla.{1,200}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Mozilla.{1,200}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "Opera Mobi.{1,100}(Opera)(?:/|\\s+)(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "Opera Mobi.{1,100}(Opera)(?:/|\\s+)(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    " \\/owa\\/[^\\/\\s]{1,30}(%40|@)[^\\/\\s\\.]{1,30}\\.[^\\/\\s]{2,3}\\/powershell ",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    " \\/owa\\/[^\\/\\s]{1,30}(%40|@)[^\\/\\s\\.]{1,30}\\.[^\\/\\s]{2,3}\\/powershell ",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Android Application[^\\-]{1,300} - (Sony) ?(Ericsson|) (.{1,200}) \\w{1,20} - ",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Android Application[^\\-]{1,300} - (Sony) ?(Ericsson|) (.{1,200}) \\w{1,20} - ",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "C:\\\\Windows\\\\System32\\\\drivers\\\\vbox.{15}\\.(sys|dll)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "C:\\\\Windows\\\\System32\\\\drivers\\\\vbox.{15}\\.(sys|dll)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|X-Rps-CAT)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|X-Rps-CAT)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(mapi\\/nspi|EWS\\/)[^\\n]{1,400}(200|302) 0 0",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(mapi\\/nspi|EWS\\/)[^\\n]{1,400}(200|302) 0 0",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "AppPath=C:\\\\Users\\\\[^\\\\]{1,64}\\\\AppData\\\\(Local|Roaming)\\\\[^\\\\]{1,64}\\.exe",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "AppPath=C:\\\\Users\\\\[^\\\\]{1,64}\\\\AppData\\\\(Local|Roaming)\\\\[^\\\\]{1,64}\\.exe",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "GET \\/rpc\\/ &CorrelationID=<empty>;&RequestId=[^\\n]{40,600} (200|301|302)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "GET \\/rpc\\/ &CorrelationID=<empty>;&RequestId=[^\\n]{40,600} (200|301|302)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "POST \\/ecp\\/[^\\n]{100,600} (ExchangeServicesClient\\/0\\.0\\.0\\.0|python-requests\\/2\\.19\\.1|python-requests\\/2\\.25\\.1)[^\\n]{200,600} (200|301|302) ",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "POST \\/ecp\\/[^\\n]{100,600} (ExchangeServicesClient\\/0\\.0\\.0\\.0|python-requests\\/2\\.19\\.1|python-requests\\/2\\.25\\.1)[^\\n]{200,600} (200|301|302) ",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|mapi\\/nspi|EWS\\/|X-Rps-CAT)[^\\n]{1,400}401 0 0",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|mapi\\/nspi|EWS\\/|X-Rps-CAT)[^\\n]{1,400}401 0 0",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "POST \\/owa\\/auth\\/Current\\/[^\\n]{100,600} (DuckDuckBot\\/1\\.0;\\+\\(\\+http:\\/\\/duckduckgo\\.com\\/duckduckbot\\.html\\)|facebookexternalhit\\/1\\.1\\+\\(\\+http:\\/\\/www\\.facebook\\.com\\/externalhit_uatext\\.php\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Bingbot\\/2\\.0;\\+\\+http:\\/\\/www\\.bing\\.com\\/bingbot\\.htm\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Googlebot\\/2\\.1;\\+\\+http:\\/\\/www\\.google\\.com\\/bot\\.html|Mozilla\\/5\\.0\\+\\(compatible;\\+Konqueror\\/3\\.5;\\+Linux\\)\\+KHTML\\/3\\.5\\.5\\+\\(like\\+Gecko\\)\\+\\(Exabot-Thumbnails\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Yahoo!\\+Slurp;\\+http:\\/\\/help\\.yahoo\\.com\\/help\\/us\\/ysearch\\/slurp\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+YandexBot\\/3\\.0;\\+\\+http:\\/\\/yandex\\.com\\/bots\\)|Mozilla\\/5\\.0\\+\\(X11;\\+Linux\\+x86_64\\)\\+AppleWebKit\\/537\\.36\\+\\(KHTML,\\+like\\+Gecko\\)\\+Chrome\\/51\\.0\\.2704\\.103\\+Safari\\/537\\.3)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "POST \\/owa\\/auth\\/Current\\/[^\\n]{100,600} (DuckDuckBot\\/1\\.0;\\+\\(\\+http:\\/\\/duckduckgo\\.com\\/duckduckbot\\.html\\)|facebookexternalhit\\/1\\.1\\+\\(\\+http:\\/\\/www\\.facebook\\.com\\/externalhit_uatext\\.php\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Bingbot\\/2\\.0;\\+\\+http:\\/\\/www\\.bing\\.com\\/bingbot\\.htm\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Googlebot\\/2\\.1;\\+\\+http:\\/\\/www\\.google\\.com\\/bot\\.html|Mozilla\\/5\\.0\\+\\(compatible;\\+Konqueror\\/3\\.5;\\+Linux\\)\\+KHTML\\/3\\.5\\.5\\+\\(like\\+Gecko\\)\\+\\(Exabot-Thumbnails\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Yahoo!\\+Slurp;\\+http:\\/\\/help\\.yahoo\\.com\\/help\\/us\\/ysearch\\/slurp\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+YandexBot\\/3\\.0;\\+\\+http:\\/\\/yandex\\.com\\/bots\\)|Mozilla\\/5\\.0\\+\\(X11;\\+Linux\\+x86_64\\)\\+AppleWebKit\\/537\\.36\\+\\(KHTML,\\+like\\+Gecko\\)\\+Chrome\\/51\\.0\\.2704\\.103\\+Safari\\/537\\.3)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "file:\\/\\/\\/\\\\\\\\[^\"']{6,600}\\.(docx|txt|pdf|xlsx|pptx|odt|etc|jpg|png|gif|bmp|tiff|svg|mp4|avi|mov|wmv|flv|mkv|mp3|wav|aac|flac|ogg|wma|exe|msi|bat|cmd|ps1|zip|rar|7z|targz|iso|dll|sys|ini|cfg|reg|html|css|java|py|c|cpp|db|sql|mdb|accdb|sqlite|eml|pst|ost|mbox|htm|php|asp|jsp|xml|ttf|otf|woff|woff2|rtf|chm|hta|js|lnk|vbe|vbs|wsf|xls|xlsm|xltm|xlt|doc|docm|dot|dotm)!",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "file:\\/\\/\\/\\\\\\\\[^\"']{6,600}\\.(docx|txt|pdf|xlsx|pptx|odt|etc|jpg|png|gif|bmp|tiff|svg|mp4|avi|mov|wmv|flv|mkv|mp3|wav|aac|flac|ogg|wma|exe|msi|bat|cmd|ps1|zip|rar|7z|targz|iso|dll|sys|ini|cfg|reg|html|css|java|py|c|cpp|db|sql|mdb|accdb|sqlite|eml|pst|ost|mbox|htm|php|asp|jsp|xml|ttf|otf|woff|woff2|rtf|chm|hta|js|lnk|vbe|vbs|wsf|xls|xlsm|xltm|xlt|doc|docm|dot|dotm)!",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Mozilla.{1,200}Mobile.{1,100}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Mozilla.{1,200}Mobile.{1,100}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Mozilla.{1,100}Mobile.{1,100}(AspiegelBot|PetalBot)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Mozilla.{1,100}Mobile.{1,100}(AspiegelBot|PetalBot)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Mozilla.{1,200}Mobile.{1,100}(Phantom\\/ios|Phantom\\/android).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Mozilla.{1,200}Mobile.{1,100}(Phantom\\/ios|Phantom\\/android).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)([^;]{1,200}); {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)([^;]{1,200}); {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:SAMSUNG)[^;]{0,200}; {0,2}(?:SAMSUNG |)([^;,\\.\\)]+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:SAMSUNG)[^;]{0,200}; {0,2}(?:SAMSUNG |)([^;,\\.\\)]+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:TOSHIBA|FujitsuToshibaMobileCommun)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:TOSHIBA|FujitsuToshibaMobileCommun)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:ASUS|Asus)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:ASUS|Asus)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:HTC|Htc|HTC_blocked[^;]{0,200})[^;]{0,200}; {0,2}(?:HTC|)([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:HTC|Htc|HTC_blocked[^;]{0,200})[^;]{0,200}; {0,2}(?:HTC|)([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:ALCATEL)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:ALCATEL)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:HUAWEI)[^;]{0,200}; {0,2}(?:HUAWEI |)([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:HUAWEI)[^;]{0,200}; {0,2}(?:HUAWEI |)([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:Microsoft(?: Corporation|))[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:Microsoft(?: Corporation|))[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:rv:11; |)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)(\\d{3,10}[^;\\)]*)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:rv:11; |)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)(\\d{3,10}[^;\\)]*)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(RM-\\d{3,})",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(RM-\\d{3,})",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4917usize,
        id: "9719a08bdfbac293",
        pattern: "Intel Mac OS X.+(CriOS|EdgiOS)/\\d+",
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
        index: 4861usize,
        id: "38ac0b95e38c72a5",
        pattern: "Gecko/\\d+ (Lightning)/(\\d+)\\.(\\d+)\\.?((?:[ab]?\\d+[a-z]*)|(?:\\d*))",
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
        index: 13310usize,
        id: "0f85b38cca2f2c35",
        pattern: "general_log_file[^&]+\\.php(\\x22|\\x27|\\s|%27|%22|%20)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Neutrino/neutrino.rules",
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
        index: 4834usize,
        id: "233acfcfb1c296d6",
        pattern: "FILE \"[^\"]+\" (BINARY|MOTOROLA|AIFF|WAVE|MP3)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.php",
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
        index: 4645usize,
        id: "45a8d5507a16bde4",
        pattern: "Auth\\|a:\\d+:\\{s:4:\"User\";a:\\d+:\\{s:2:\"id\";(?:s:\\d+:\"(\\d+)\"|i:(\\d+))",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/Tools/SessionStore.php",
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
        index: 6516usize,
        id: "e2506896b800a748",
        pattern: "\\(Symbian; U; S60 V5; [A-z]{2}\\-[A-z]{2}; (SonyEricsson|Samsung|Nokia|LG)([^;/]{1,100}?)\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4990usize,
        id: "5e099ea1e63b463d",
        pattern: "Mozilla.{1,200}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5039usize,
        id: "9af1b6f5dd02ceea",
        pattern: "Opera Mobi.{1,100}(Opera)(?:/|\\s+)(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 172usize,
        id: "e1bb99ae2bf0d2b5",
        pattern: " \\/owa\\/[^\\/\\s]{1,30}(%40|@)[^\\/\\s\\.]{1,30}\\.[^\\/\\s]{2,3}\\/powershell ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxynotshell_owassrf_dec22.yar",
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
        index: 4607usize,
        id: "a5ca1584225185bf",
        pattern: "Android Application[^\\-]{1,300} - (Sony) ?(Ericsson|) (.{1,200}) \\w{1,20} - ",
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
        index: 4672usize,
        id: "0712be9bd4452fd9",
        pattern: "C:\\\\Windows\\\\System32\\\\drivers\\\\vbox.{15}\\.(sys|dll)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 169usize,
        id: "1501c56c7b632605",
        pattern: " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|X-Rps-CAT)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
        index: 168usize,
        id: "502a1eac526a66aa",
        pattern: " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(mapi\\/nspi|EWS\\/)[^\\n]{1,400}(200|302) 0 0",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
        index: 4625usize,
        id: "81708071b9967615",
        pattern: "AppPath=C:\\\\Users\\\\[^\\\\]{1,64}\\\\AppData\\\\(Local|Roaming)\\\\[^\\\\]{1,64}\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_wer_files.yar",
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
        index: 4855usize,
        id: "6b05e666a4e8dde3",
        pattern: "GET \\/rpc\\/ &CorrelationID=<empty>;&RequestId=[^\\n]{40,600} (200|301|302)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 5062usize,
        id: "89f1b83a87865ff1",
        pattern: "POST \\/ecp\\/[^\\n]{100,600} (ExchangeServicesClient\\/0\\.0\\.0\\.0|python-requests\\/2\\.19\\.1|python-requests\\/2\\.25\\.1)[^\\n]{200,600} (200|301|302) ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 170usize,
        id: "d43ef2bf07ae7b8d",
        pattern: " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}\\/(powershell|mapi\\/nspi|EWS\\/|X-Rps-CAT)[^\\n]{1,400}401 0 0",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
        index: 5063usize,
        id: "b75a971c324d18db",
        pattern: "POST \\/owa\\/auth\\/Current\\/[^\\n]{100,600} (DuckDuckBot\\/1\\.0;\\+\\(\\+http:\\/\\/duckduckgo\\.com\\/duckduckbot\\.html\\)|facebookexternalhit\\/1\\.1\\+\\(\\+http:\\/\\/www\\.facebook\\.com\\/externalhit_uatext\\.php\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Bingbot\\/2\\.0;\\+\\+http:\\/\\/www\\.bing\\.com\\/bingbot\\.htm\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Googlebot\\/2\\.1;\\+\\+http:\\/\\/www\\.google\\.com\\/bot\\.html|Mozilla\\/5\\.0\\+\\(compatible;\\+Konqueror\\/3\\.5;\\+Linux\\)\\+KHTML\\/3\\.5\\.5\\+\\(like\\+Gecko\\)\\+\\(Exabot-Thumbnails\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Yahoo!\\+Slurp;\\+http:\\/\\/help\\.yahoo\\.com\\/help\\/us\\/ysearch\\/slurp\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+YandexBot\\/3\\.0;\\+\\+http:\\/\\/yandex\\.com\\/bots\\)|Mozilla\\/5\\.0\\+\\(X11;\\+Linux\\+x86_64\\)\\+AppleWebKit\\/537\\.36\\+\\(KHTML,\\+like\\+Gecko\\)\\+Chrome\\/51\\.0\\.2704\\.103\\+Safari\\/537\\.3)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 13274usize,
        id: "e9cbf0d51bdfa8a5",
        pattern: "file:\\/\\/\\/\\\\\\\\[^\"']{6,600}\\.(docx|txt|pdf|xlsx|pptx|odt|etc|jpg|png|gif|bmp|tiff|svg|mp4|avi|mov|wmv|flv|mkv|mp3|wav|aac|flac|ogg|wma|exe|msi|bat|cmd|ps1|zip|rar|7z|targz|iso|dll|sys|ini|cfg|reg|html|css|java|py|c|cpp|db|sql|mdb|accdb|sqlite|eml|pst|ost|mbox|htm|php|asp|jsp|xml|ttf|otf|woff|woff2|rtf|chm|hta|js|lnk|vbe|vbs|wsf|xls|xlsm|xltm|xlt|doc|docm|dot|dotm)!",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_outlook_cve_2024_21413.yar",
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
        index: 4993usize,
        id: "578686757136df27",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Ddg)/(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4989usize,
        id: "b2cf3a777f2a2822",
        pattern: "Mozilla.{1,100}Mobile.{1,100}(AspiegelBot|PetalBot)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5000usize,
        id: "aed11a69c41ff55b",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Phantom\\/ios|Phantom\\/android).(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5258usize,
        id: "e7b874ed97f18b63",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)([^;]{1,200}); {0,2}([^;,\\)]+)",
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
        index: 5256usize,
        id: "a3717da6367a0c07",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:SAMSUNG)[^;]{0,200}; {0,2}(?:SAMSUNG |)([^;,\\.\\)]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5257usize,
        id: "86918cc1129803fe",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:TOSHIBA|FujitsuToshibaMobileCommun)[^;]{0,200}; {0,2}([^;,\\)]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5254usize,
        id: "c136d5fd46c80131",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:ASUS|Asus)[^;]{0,200}; {0,2}([^;,\\)]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5255usize,
        id: "bd66cb193a2fb87f",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|WpsLondonTest; ?|)(?:HTC|Htc|HTC_blocked[^;]{0,200})[^;]{0,200}; {0,2}(?:HTC|)([^;,\\)]+)",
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
        index: 5247usize,
        id: "835c61baf07264b5",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:ALCATEL)[^;]{0,200}; {0,2}([^;,\\)]+)",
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
        index: 5249usize,
        id: "cd9377dd9ebeb64b",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:HUAWEI)[^;]{0,200}; {0,2}(?:HUAWEI |)([^;,\\)]+)",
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
        index: 5251usize,
        id: "98b3cecf30d0b2fb",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:Microsoft(?: Corporation|))[^;]{0,200}; {0,2}([^;,\\)]+)",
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
        index: 5253usize,
        id: "3e237a10ff155a5d",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:rv:11; |)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(?:NOKIA ?|Nokia ?|LUMIA ?|[Ll]umia ?|)(\\d{3,10}[^;\\)]*)",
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
        index: 5252usize,
        id: "16768d3a62e35595",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:NOKIA|Nokia)[^;]{0,200}; {0,2}(RM-\\d{3,})",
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
    fn setup_native_9719a08bdfbac293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9719A08BDFBAC293,
        GROUP_NAME,
        "count_pcre_intel_mac_os_x_9719a08bdfbac293"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::space_run(args = (8usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::alternating(args = (10usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9719a08bdfbac293)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9719a08bdfbac293)]
    fn native_9719a08bdfbac293(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9719a08bdfbac293"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9719a08bdfbac293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9719A08BDFBAC293,
        GROUP_NAME,
        "count_rust_intel_mac_os_x_9719a08bdfbac293"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9719a08bdfbac293)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9719a08bdfbac293)]
    fn rust_9719a08bdfbac293(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9719a08bdfbac293"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9719a08bdfbac293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9719A08BDFBAC293,
        GROUP_NAME,
        "count_rust_intel_mac_os_x_9719a08bdfbac293"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9719a08bdfbac293)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9719a08bdfbac293)]
    fn reference_9719a08bdfbac293(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9719a08bdfbac293"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38ac0b95e38c72a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38AC0B95E38C72A5,
        GROUP_NAME,
        "count_pcre_gecko_d_lightning_d_38ac0b95e38c72a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38ac0b95e38c72a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38ac0b95e38c72a5)]
    fn native_38ac0b95e38c72a5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38ac0b95e38c72a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38ac0b95e38c72a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38AC0B95E38C72A5,
        GROUP_NAME,
        "count_rust_gecko_d_lightning_d_38ac0b95e38c72a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38ac0b95e38c72a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38ac0b95e38c72a5)]
    fn rust_38ac0b95e38c72a5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38ac0b95e38c72a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38ac0b95e38c72a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38AC0B95E38C72A5,
        GROUP_NAME,
        "count_rust_gecko_d_lightning_d_38ac0b95e38c72a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38ac0b95e38c72a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38ac0b95e38c72a5)]
    fn reference_38ac0b95e38c72a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38ac0b95e38c72a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f85b38cca2f2c35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F85B38CCA2F2C35,
        GROUP_NAME,
        "count_rust_general_log_file_php_0f85b38cca2f2c35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f85b38cca2f2c35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f85b38cca2f2c35)]
    fn rust_0f85b38cca2f2c35(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f85b38cca2f2c35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f85b38cca2f2c35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F85B38CCA2F2C35,
        GROUP_NAME,
        "count_rust_general_log_file_php_0f85b38cca2f2c35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f85b38cca2f2c35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f85b38cca2f2c35)]
    fn reference_0f85b38cca2f2c35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f85b38cca2f2c35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_233acfcfb1c296d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_233ACFCFB1C296D6,
        GROUP_NAME,
        "count_rust_file_binary_motorola_aiff_233acfcfb1c296d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_233acfcfb1c296d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_233acfcfb1c296d6)]
    fn rust_233acfcfb1c296d6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_233acfcfb1c296d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_233acfcfb1c296d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_233ACFCFB1C296D6,
        GROUP_NAME,
        "count_rust_file_binary_motorola_aiff_233acfcfb1c296d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_233acfcfb1c296d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_233acfcfb1c296d6)]
    fn reference_233acfcfb1c296d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_233acfcfb1c296d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45a8d5507a16bde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45A8D5507A16BDE4,
        GROUP_NAME,
        "count_pcre_auth_a_d_s_45a8d5507a16bde4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::space_run(args = (8usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::alternating(args = (10usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45a8d5507a16bde4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45a8d5507a16bde4)]
    fn native_45a8d5507a16bde4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45a8d5507a16bde4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45a8d5507a16bde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45A8D5507A16BDE4,
        GROUP_NAME,
        "count_rust_auth_a_d_s_45a8d5507a16bde4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45a8d5507a16bde4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45a8d5507a16bde4)]
    fn rust_45a8d5507a16bde4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45a8d5507a16bde4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45a8d5507a16bde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45A8D5507A16BDE4,
        GROUP_NAME,
        "count_rust_auth_a_d_s_45a8d5507a16bde4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45a8d5507a16bde4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45a8d5507a16bde4)]
    fn reference_45a8d5507a16bde4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45a8d5507a16bde4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2506896b800a748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2506896B800A748,
        GROUP_NAME,
        "count_pcre_symbian_u_s60_v5_e2506896b800a748"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2506896b800a748)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2506896b800a748)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2506896b800a748)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2506896b800a748)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2506896b800a748)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2506896b800a748)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2506896b800a748)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2506896b800a748)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2506896b800a748)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2506896b800a748)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2506896b800a748)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2506896b800a748)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2506896b800a748)]
    fn native_e2506896b800a748(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2506896b800a748"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2506896b800a748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2506896B800A748,
        GROUP_NAME,
        "count_rust_symbian_u_s60_v5_e2506896b800a748"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2506896b800a748)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2506896b800a748)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2506896b800a748)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2506896b800a748)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2506896b800a748)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2506896b800a748)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2506896b800a748)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2506896b800a748)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2506896b800a748)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2506896b800a748)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2506896b800a748)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2506896b800a748)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2506896b800a748)]
    fn rust_e2506896b800a748(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2506896b800a748"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2506896b800a748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2506896B800A748,
        GROUP_NAME,
        "count_rust_symbian_u_s60_v5_e2506896b800a748"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2506896b800a748)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2506896b800a748)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2506896b800a748)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2506896b800a748)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2506896b800a748)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2506896b800a748)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2506896b800a748)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2506896b800a748)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2506896b800a748)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2506896b800a748)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2506896b800a748)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2506896b800a748)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2506896b800a748)]
    fn reference_e2506896b800a748(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2506896b800a748"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e099ea1e63b463d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E099EA1E63B463D,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_ddg_5e099ea1e63b463d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e099ea1e63b463d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e099ea1e63b463d)]
    fn native_5e099ea1e63b463d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e099ea1e63b463d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e099ea1e63b463d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E099EA1E63B463D,
        GROUP_NAME,
        "count_rust_mozilla_1_200_ddg_5e099ea1e63b463d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e099ea1e63b463d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e099ea1e63b463d)]
    fn rust_5e099ea1e63b463d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e099ea1e63b463d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e099ea1e63b463d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E099EA1E63B463D,
        GROUP_NAME,
        "count_rust_mozilla_1_200_ddg_5e099ea1e63b463d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e099ea1e63b463d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e099ea1e63b463d)]
    fn reference_5e099ea1e63b463d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e099ea1e63b463d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9af1b6f5dd02ceea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AF1B6F5DD02CEEA,
        GROUP_NAME,
        "count_pcre_opera_mobi_1_100_9af1b6f5dd02ceea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::space_run(args = (8usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::alternating(args = (10usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9af1b6f5dd02ceea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9af1b6f5dd02ceea)]
    fn native_9af1b6f5dd02ceea(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9af1b6f5dd02ceea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9af1b6f5dd02ceea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AF1B6F5DD02CEEA,
        GROUP_NAME,
        "count_rust_opera_mobi_1_100_9af1b6f5dd02ceea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9af1b6f5dd02ceea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9af1b6f5dd02ceea)]
    fn rust_9af1b6f5dd02ceea(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9af1b6f5dd02ceea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9af1b6f5dd02ceea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AF1B6F5DD02CEEA,
        GROUP_NAME,
        "count_rust_opera_mobi_1_100_9af1b6f5dd02ceea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9af1b6f5dd02ceea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9af1b6f5dd02ceea)]
    fn reference_9af1b6f5dd02ceea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9af1b6f5dd02ceea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1bb99ae2bf0d2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1BB99AE2BF0D2B5,
        GROUP_NAME,
        "count_pcre_owa_s_1_30_e1bb99ae2bf0d2b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1bb99ae2bf0d2b5)]
    fn native_e1bb99ae2bf0d2b5(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1bb99ae2bf0d2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1bb99ae2bf0d2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1BB99AE2BF0D2B5,
        GROUP_NAME,
        "count_rust_owa_s_1_30_e1bb99ae2bf0d2b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1bb99ae2bf0d2b5)]
    fn rust_e1bb99ae2bf0d2b5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1bb99ae2bf0d2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1bb99ae2bf0d2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1BB99AE2BF0D2B5,
        GROUP_NAME,
        "count_rust_owa_s_1_30_e1bb99ae2bf0d2b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1bb99ae2bf0d2b5)]
    fn reference_e1bb99ae2bf0d2b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1bb99ae2bf0d2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5ca1584225185bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5CA1584225185BF,
        GROUP_NAME,
        "count_pcre_android_application_1_300_a5ca1584225185bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5ca1584225185bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5ca1584225185bf)]
    fn native_a5ca1584225185bf(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5ca1584225185bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5ca1584225185bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5CA1584225185BF,
        GROUP_NAME,
        "count_rust_android_application_1_300_a5ca1584225185bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5ca1584225185bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5ca1584225185bf)]
    fn rust_a5ca1584225185bf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5ca1584225185bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5ca1584225185bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5CA1584225185BF,
        GROUP_NAME,
        "count_rust_android_application_1_300_a5ca1584225185bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5ca1584225185bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5ca1584225185bf)]
    fn reference_a5ca1584225185bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5ca1584225185bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0712be9bd4452fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0712BE9BD4452FD9,
        GROUP_NAME,
        "count_rust_c_windows_system32_drivers_0712be9bd4452fd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0712be9bd4452fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0712be9bd4452fd9)]
    fn rust_0712be9bd4452fd9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0712be9bd4452fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0712be9bd4452fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0712BE9BD4452FD9,
        GROUP_NAME,
        "count_rust_c_windows_system32_drivers_0712be9bd4452fd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0712be9bd4452fd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0712be9bd4452fd9)]
    fn reference_0712be9bd4452fd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0712be9bd4452fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1501c56c7b632605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1501C56C7B632605,
        GROUP_NAME,
        "count_pcre_autodiscover_autodiscover_js_1501c56c7b632605"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1501c56c7b632605)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1501c56c7b632605)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1501c56c7b632605)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1501c56c7b632605)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1501c56c7b632605)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1501c56c7b632605)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1501c56c7b632605)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1501c56c7b632605)]
    #[bench::space_run(args = (8usize), setup = setup_native_1501c56c7b632605)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1501c56c7b632605)]
    #[bench::alternating(args = (10usize), setup = setup_native_1501c56c7b632605)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1501c56c7b632605)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1501c56c7b632605)]
    fn native_1501c56c7b632605(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1501c56c7b632605"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1501c56c7b632605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1501C56C7B632605,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_1501c56c7b632605"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1501c56c7b632605)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1501c56c7b632605)]
    fn rust_1501c56c7b632605(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1501c56c7b632605"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1501c56c7b632605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1501C56C7B632605,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_1501c56c7b632605"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1501c56c7b632605)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1501c56c7b632605)]
    fn reference_1501c56c7b632605(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1501c56c7b632605"
        );
        std::hint::black_box(result)
    }
    fn setup_native_502a1eac526a66aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_502A1EAC526A66AA,
        GROUP_NAME,
        "count_pcre_autodiscover_autodiscover_js_502a1eac526a66aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_502a1eac526a66aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_502a1eac526a66aa)]
    fn native_502a1eac526a66aa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_502a1eac526a66aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_502a1eac526a66aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_502A1EAC526A66AA,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_502a1eac526a66aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_502a1eac526a66aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_502a1eac526a66aa)]
    fn rust_502a1eac526a66aa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_502a1eac526a66aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_502a1eac526a66aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_502A1EAC526A66AA,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_502a1eac526a66aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_502a1eac526a66aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_502a1eac526a66aa)]
    fn reference_502a1eac526a66aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_502a1eac526a66aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81708071b9967615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81708071B9967615,
        GROUP_NAME,
        "count_pcre_apppath_c_users_1_81708071b9967615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81708071b9967615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81708071b9967615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81708071b9967615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81708071b9967615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81708071b9967615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81708071b9967615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81708071b9967615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81708071b9967615)]
    #[bench::space_run(args = (8usize), setup = setup_native_81708071b9967615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81708071b9967615)]
    #[bench::alternating(args = (10usize), setup = setup_native_81708071b9967615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81708071b9967615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81708071b9967615)]
    fn native_81708071b9967615(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81708071b9967615"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81708071b9967615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81708071B9967615,
        GROUP_NAME,
        "count_rust_apppath_c_users_1_81708071b9967615"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81708071b9967615)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81708071b9967615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81708071b9967615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81708071b9967615)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81708071b9967615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81708071b9967615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81708071b9967615)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81708071b9967615)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81708071b9967615)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81708071b9967615)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81708071b9967615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81708071b9967615)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81708071b9967615)]
    fn rust_81708071b9967615(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81708071b9967615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81708071b9967615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81708071B9967615,
        GROUP_NAME,
        "count_rust_apppath_c_users_1_81708071b9967615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81708071b9967615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81708071b9967615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81708071b9967615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81708071b9967615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81708071b9967615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81708071b9967615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81708071b9967615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81708071b9967615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81708071b9967615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81708071b9967615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81708071b9967615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81708071b9967615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81708071b9967615)]
    fn reference_81708071b9967615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81708071b9967615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b05e666a4e8dde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B05E666A4E8DDE3,
        GROUP_NAME,
        "count_pcre_get_rpc_correlationid_empty_6b05e666a4e8dde3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b05e666a4e8dde3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b05e666a4e8dde3)]
    fn native_6b05e666a4e8dde3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b05e666a4e8dde3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b05e666a4e8dde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B05E666A4E8DDE3,
        GROUP_NAME,
        "count_rust_get_rpc_correlationid_empty_6b05e666a4e8dde3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b05e666a4e8dde3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b05e666a4e8dde3)]
    fn rust_6b05e666a4e8dde3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b05e666a4e8dde3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b05e666a4e8dde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B05E666A4E8DDE3,
        GROUP_NAME,
        "count_rust_get_rpc_correlationid_empty_6b05e666a4e8dde3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b05e666a4e8dde3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b05e666a4e8dde3)]
    fn reference_6b05e666a4e8dde3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b05e666a4e8dde3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89f1b83a87865ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89F1B83A87865FF1,
        GROUP_NAME,
        "count_pcre_post_ecp_n_100_89f1b83a87865ff1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::space_run(args = (8usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::alternating(args = (10usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89f1b83a87865ff1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89f1b83a87865ff1)]
    fn native_89f1b83a87865ff1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89f1b83a87865ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89f1b83a87865ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89F1B83A87865FF1,
        GROUP_NAME,
        "count_rust_post_ecp_n_100_89f1b83a87865ff1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89f1b83a87865ff1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89f1b83a87865ff1)]
    fn rust_89f1b83a87865ff1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89f1b83a87865ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89f1b83a87865ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89F1B83A87865FF1,
        GROUP_NAME,
        "count_rust_post_ecp_n_100_89f1b83a87865ff1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89f1b83a87865ff1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89f1b83a87865ff1)]
    fn reference_89f1b83a87865ff1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89f1b83a87865ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d43ef2bf07ae7b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D43EF2BF07AE7B8D,
        GROUP_NAME,
        "count_pcre_autodiscover_autodiscover_js_d43ef2bf07ae7b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d43ef2bf07ae7b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d43ef2bf07ae7b8d)]
    fn native_d43ef2bf07ae7b8d(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d43ef2bf07ae7b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d43ef2bf07ae7b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D43EF2BF07AE7B8D,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_d43ef2bf07ae7b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d43ef2bf07ae7b8d)]
    fn rust_d43ef2bf07ae7b8d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d43ef2bf07ae7b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d43ef2bf07ae7b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D43EF2BF07AE7B8D,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_d43ef2bf07ae7b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d43ef2bf07ae7b8d)]
    fn reference_d43ef2bf07ae7b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d43ef2bf07ae7b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b75a971c324d18db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B75A971C324D18DB,
        GROUP_NAME,
        "count_pcre_post_owa_auth_current_b75a971c324d18db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b75a971c324d18db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b75a971c324d18db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b75a971c324d18db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b75a971c324d18db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b75a971c324d18db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b75a971c324d18db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b75a971c324d18db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b75a971c324d18db)]
    #[bench::space_run(args = (8usize), setup = setup_native_b75a971c324d18db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b75a971c324d18db)]
    #[bench::alternating(args = (10usize), setup = setup_native_b75a971c324d18db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b75a971c324d18db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b75a971c324d18db)]
    fn native_b75a971c324d18db(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b75a971c324d18db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b75a971c324d18db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B75A971C324D18DB,
        GROUP_NAME,
        "count_rust_post_owa_auth_current_b75a971c324d18db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b75a971c324d18db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b75a971c324d18db)]
    fn rust_b75a971c324d18db(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b75a971c324d18db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b75a971c324d18db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B75A971C324D18DB,
        GROUP_NAME,
        "count_rust_post_owa_auth_current_b75a971c324d18db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b75a971c324d18db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b75a971c324d18db)]
    fn reference_b75a971c324d18db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b75a971c324d18db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9cbf0d51bdfa8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9CBF0D51BDFA8A5,
        GROUP_NAME,
        "count_pcre_file_6_600_docx_e9cbf0d51bdfa8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9cbf0d51bdfa8a5)]
    fn native_e9cbf0d51bdfa8a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9cbf0d51bdfa8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9cbf0d51bdfa8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9CBF0D51BDFA8A5,
        GROUP_NAME,
        "count_rust_file_6_600_docx_e9cbf0d51bdfa8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9cbf0d51bdfa8a5)]
    fn rust_e9cbf0d51bdfa8a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9cbf0d51bdfa8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9cbf0d51bdfa8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9CBF0D51BDFA8A5,
        GROUP_NAME,
        "count_rust_file_6_600_docx_e9cbf0d51bdfa8a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9cbf0d51bdfa8a5)]
    fn reference_e9cbf0d51bdfa8a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9cbf0d51bdfa8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_578686757136df27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_578686757136DF27,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_578686757136df27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_578686757136df27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_578686757136df27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_578686757136df27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_578686757136df27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_578686757136df27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_578686757136df27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_578686757136df27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_578686757136df27)]
    #[bench::space_run(args = (8usize), setup = setup_native_578686757136df27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_578686757136df27)]
    #[bench::alternating(args = (10usize), setup = setup_native_578686757136df27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_578686757136df27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_578686757136df27)]
    fn native_578686757136df27(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_578686757136df27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_578686757136df27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_578686757136DF27,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_578686757136df27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_578686757136df27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_578686757136df27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_578686757136df27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_578686757136df27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_578686757136df27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_578686757136df27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_578686757136df27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_578686757136df27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_578686757136df27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_578686757136df27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_578686757136df27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_578686757136df27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_578686757136df27)]
    fn rust_578686757136df27(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_578686757136df27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_578686757136df27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_578686757136DF27,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_578686757136df27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_578686757136df27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_578686757136df27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_578686757136df27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_578686757136df27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_578686757136df27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_578686757136df27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_578686757136df27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_578686757136df27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_578686757136df27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_578686757136df27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_578686757136df27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_578686757136df27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_578686757136df27)]
    fn reference_578686757136df27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_578686757136df27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2cf3a777f2a2822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2CF3A777F2A2822,
        GROUP_NAME,
        "count_pcre_mozilla_1_100_mobile_b2cf3a777f2a2822"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2cf3a777f2a2822)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2cf3a777f2a2822)]
    fn native_b2cf3a777f2a2822(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2cf3a777f2a2822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2cf3a777f2a2822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2CF3A777F2A2822,
        GROUP_NAME,
        "count_rust_mozilla_1_100_mobile_b2cf3a777f2a2822"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2cf3a777f2a2822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2cf3a777f2a2822)]
    fn rust_b2cf3a777f2a2822(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2cf3a777f2a2822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2cf3a777f2a2822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2CF3A777F2A2822,
        GROUP_NAME,
        "count_rust_mozilla_1_100_mobile_b2cf3a777f2a2822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2cf3a777f2a2822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2cf3a777f2a2822)]
    fn reference_b2cf3a777f2a2822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2cf3a777f2a2822"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aed11a69c41ff55b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AED11A69C41FF55B,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_aed11a69c41ff55b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aed11a69c41ff55b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aed11a69c41ff55b)]
    fn native_aed11a69c41ff55b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aed11a69c41ff55b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aed11a69c41ff55b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AED11A69C41FF55B,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_aed11a69c41ff55b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aed11a69c41ff55b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aed11a69c41ff55b)]
    fn rust_aed11a69c41ff55b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aed11a69c41ff55b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aed11a69c41ff55b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AED11A69C41FF55B,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_aed11a69c41ff55b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aed11a69c41ff55b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aed11a69c41ff55b)]
    fn reference_aed11a69c41ff55b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aed11a69c41ff55b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7b874ed97f18b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7B874ED97F18B63,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_e7b874ed97f18b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7b874ed97f18b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7b874ed97f18b63)]
    fn native_e7b874ed97f18b63(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7b874ed97f18b63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7b874ed97f18b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7B874ED97F18B63,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_e7b874ed97f18b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7b874ed97f18b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7b874ed97f18b63)]
    fn rust_e7b874ed97f18b63(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7b874ed97f18b63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7b874ed97f18b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7B874ED97F18B63,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_e7b874ed97f18b63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7b874ed97f18b63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7b874ed97f18b63)]
    fn reference_e7b874ed97f18b63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7b874ed97f18b63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3717da6367a0c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3717DA6367A0C07,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_a3717da6367a0c07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3717da6367a0c07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3717da6367a0c07)]
    fn native_a3717da6367a0c07(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3717da6367a0c07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3717da6367a0c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3717DA6367A0C07,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_a3717da6367a0c07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3717da6367a0c07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3717da6367a0c07)]
    fn rust_a3717da6367a0c07(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3717da6367a0c07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3717da6367a0c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3717DA6367A0C07,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_a3717da6367a0c07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3717da6367a0c07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3717da6367a0c07)]
    fn reference_a3717da6367a0c07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3717da6367a0c07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86918cc1129803fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86918CC1129803FE,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_86918cc1129803fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86918cc1129803fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86918cc1129803fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86918cc1129803fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86918cc1129803fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86918cc1129803fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86918cc1129803fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86918cc1129803fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86918cc1129803fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_86918cc1129803fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86918cc1129803fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_86918cc1129803fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86918cc1129803fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86918cc1129803fe)]
    fn native_86918cc1129803fe(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86918cc1129803fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86918cc1129803fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86918CC1129803FE,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_86918cc1129803fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86918cc1129803fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86918cc1129803fe)]
    fn rust_86918cc1129803fe(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86918cc1129803fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86918cc1129803fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86918CC1129803FE,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_86918cc1129803fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86918cc1129803fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86918cc1129803fe)]
    fn reference_86918cc1129803fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86918cc1129803fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c136d5fd46c80131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C136D5FD46C80131,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_c136d5fd46c80131"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::space_run(args = (8usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::alternating(args = (10usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c136d5fd46c80131)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c136d5fd46c80131)]
    fn native_c136d5fd46c80131(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c136d5fd46c80131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c136d5fd46c80131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C136D5FD46C80131,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_c136d5fd46c80131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c136d5fd46c80131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c136d5fd46c80131)]
    fn rust_c136d5fd46c80131(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c136d5fd46c80131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c136d5fd46c80131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C136D5FD46C80131,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_c136d5fd46c80131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c136d5fd46c80131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c136d5fd46c80131)]
    fn reference_c136d5fd46c80131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c136d5fd46c80131"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd66cb193a2fb87f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD66CB193A2FB87F,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_bd66cb193a2fb87f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd66cb193a2fb87f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd66cb193a2fb87f)]
    fn native_bd66cb193a2fb87f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd66cb193a2fb87f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd66cb193a2fb87f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD66CB193A2FB87F,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_bd66cb193a2fb87f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd66cb193a2fb87f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd66cb193a2fb87f)]
    fn rust_bd66cb193a2fb87f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd66cb193a2fb87f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd66cb193a2fb87f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD66CB193A2FB87F,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_bd66cb193a2fb87f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd66cb193a2fb87f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd66cb193a2fb87f)]
    fn reference_bd66cb193a2fb87f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd66cb193a2fb87f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_835c61baf07264b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_835C61BAF07264B5,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_835c61baf07264b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_835c61baf07264b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_835c61baf07264b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_835c61baf07264b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_835c61baf07264b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_835c61baf07264b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_835c61baf07264b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_835c61baf07264b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_835c61baf07264b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_835c61baf07264b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_835c61baf07264b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_835c61baf07264b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_835c61baf07264b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_835c61baf07264b5)]
    fn native_835c61baf07264b5(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_835c61baf07264b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_835c61baf07264b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_835C61BAF07264B5,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_835c61baf07264b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_835c61baf07264b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_835c61baf07264b5)]
    fn rust_835c61baf07264b5(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_835c61baf07264b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_835c61baf07264b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_835C61BAF07264B5,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_835c61baf07264b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_835c61baf07264b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_835c61baf07264b5)]
    fn reference_835c61baf07264b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_835c61baf07264b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd9377dd9ebeb64b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD9377DD9EBEB64B,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_cd9377dd9ebeb64b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd9377dd9ebeb64b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd9377dd9ebeb64b)]
    fn native_cd9377dd9ebeb64b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd9377dd9ebeb64b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd9377dd9ebeb64b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD9377DD9EBEB64B,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_cd9377dd9ebeb64b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd9377dd9ebeb64b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd9377dd9ebeb64b)]
    fn rust_cd9377dd9ebeb64b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd9377dd9ebeb64b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd9377dd9ebeb64b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD9377DD9EBEB64B,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_cd9377dd9ebeb64b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd9377dd9ebeb64b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd9377dd9ebeb64b)]
    fn reference_cd9377dd9ebeb64b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd9377dd9ebeb64b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98b3cecf30d0b2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98B3CECF30D0B2FB,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_98b3cecf30d0b2fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98b3cecf30d0b2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98b3cecf30d0b2fb)]
    fn native_98b3cecf30d0b2fb(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98b3cecf30d0b2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98b3cecf30d0b2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98B3CECF30D0B2FB,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_98b3cecf30d0b2fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98b3cecf30d0b2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98b3cecf30d0b2fb)]
    fn rust_98b3cecf30d0b2fb(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98b3cecf30d0b2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98b3cecf30d0b2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98B3CECF30D0B2FB,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_98b3cecf30d0b2fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98b3cecf30d0b2fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98b3cecf30d0b2fb)]
    fn reference_98b3cecf30d0b2fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98b3cecf30d0b2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e237a10ff155a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E237A10FF155A5D,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_3e237a10ff155a5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e237a10ff155a5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e237a10ff155a5d)]
    fn native_3e237a10ff155a5d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e237a10ff155a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e237a10ff155a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E237A10FF155A5D,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_3e237a10ff155a5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e237a10ff155a5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e237a10ff155a5d)]
    fn rust_3e237a10ff155a5d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e237a10ff155a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e237a10ff155a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E237A10FF155A5D,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_3e237a10ff155a5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e237a10ff155a5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e237a10ff155a5d)]
    fn reference_3e237a10ff155a5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e237a10ff155a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16768d3a62e35595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16768D3A62E35595,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_16768d3a62e35595"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16768d3a62e35595)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16768d3a62e35595)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16768d3a62e35595)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16768d3a62e35595)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16768d3a62e35595)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16768d3a62e35595)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16768d3a62e35595)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16768d3a62e35595)]
    #[bench::space_run(args = (8usize), setup = setup_native_16768d3a62e35595)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16768d3a62e35595)]
    #[bench::alternating(args = (10usize), setup = setup_native_16768d3a62e35595)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16768d3a62e35595)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16768d3a62e35595)]
    fn native_16768d3a62e35595(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16768d3a62e35595"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16768d3a62e35595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16768D3A62E35595,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_16768d3a62e35595"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16768d3a62e35595)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16768d3a62e35595)]
    fn rust_16768d3a62e35595(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16768d3a62e35595"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16768d3a62e35595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16768D3A62E35595,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_16768d3a62e35595"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16768d3a62e35595)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16768d3a62e35595)]
    fn reference_16768d3a62e35595(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16768d3a62e35595"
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
                criterion::BenchmarkId::new(NATIVE_9719A08BDFBAC293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9719a08bdfbac293(regime);
                    bencher.iter(|| native_9719a08bdfbac293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9719A08BDFBAC293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9719a08bdfbac293(regime);
                    bencher.iter(|| rust_9719a08bdfbac293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9719A08BDFBAC293.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9719a08bdfbac293(regime);
                    bencher.iter(|| reference_9719a08bdfbac293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38AC0B95E38C72A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38ac0b95e38c72a5(regime);
                    bencher.iter(|| native_38ac0b95e38c72a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38AC0B95E38C72A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38ac0b95e38c72a5(regime);
                    bencher.iter(|| rust_38ac0b95e38c72a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38AC0B95E38C72A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38ac0b95e38c72a5(regime);
                    bencher.iter(|| reference_38ac0b95e38c72a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F85B38CCA2F2C35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f85b38cca2f2c35(regime);
                    bencher.iter(|| rust_0f85b38cca2f2c35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F85B38CCA2F2C35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f85b38cca2f2c35(regime);
                    bencher.iter(|| reference_0f85b38cca2f2c35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_233ACFCFB1C296D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_233acfcfb1c296d6(regime);
                    bencher.iter(|| rust_233acfcfb1c296d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_233ACFCFB1C296D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_233acfcfb1c296d6(regime);
                    bencher.iter(|| reference_233acfcfb1c296d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45A8D5507A16BDE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45a8d5507a16bde4(regime);
                    bencher.iter(|| native_45a8d5507a16bde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45A8D5507A16BDE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45a8d5507a16bde4(regime);
                    bencher.iter(|| rust_45a8d5507a16bde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45A8D5507A16BDE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45a8d5507a16bde4(regime);
                    bencher.iter(|| reference_45a8d5507a16bde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2506896B800A748.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2506896b800a748(regime);
                    bencher.iter(|| native_e2506896b800a748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2506896B800A748.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2506896b800a748(regime);
                    bencher.iter(|| rust_e2506896b800a748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2506896B800A748.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2506896b800a748(regime);
                    bencher.iter(|| reference_e2506896b800a748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E099EA1E63B463D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e099ea1e63b463d(regime);
                    bencher.iter(|| native_5e099ea1e63b463d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E099EA1E63B463D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e099ea1e63b463d(regime);
                    bencher.iter(|| rust_5e099ea1e63b463d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E099EA1E63B463D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e099ea1e63b463d(regime);
                    bencher.iter(|| reference_5e099ea1e63b463d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AF1B6F5DD02CEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9af1b6f5dd02ceea(regime);
                    bencher.iter(|| native_9af1b6f5dd02ceea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AF1B6F5DD02CEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9af1b6f5dd02ceea(regime);
                    bencher.iter(|| rust_9af1b6f5dd02ceea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AF1B6F5DD02CEEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9af1b6f5dd02ceea(regime);
                    bencher.iter(|| reference_9af1b6f5dd02ceea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1BB99AE2BF0D2B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1bb99ae2bf0d2b5(regime);
                    bencher.iter(|| native_e1bb99ae2bf0d2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1BB99AE2BF0D2B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1bb99ae2bf0d2b5(regime);
                    bencher.iter(|| rust_e1bb99ae2bf0d2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1BB99AE2BF0D2B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1bb99ae2bf0d2b5(regime);
                    bencher.iter(|| reference_e1bb99ae2bf0d2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5CA1584225185BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5ca1584225185bf(regime);
                    bencher.iter(|| native_a5ca1584225185bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5CA1584225185BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5ca1584225185bf(regime);
                    bencher.iter(|| rust_a5ca1584225185bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5CA1584225185BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5ca1584225185bf(regime);
                    bencher.iter(|| reference_a5ca1584225185bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0712BE9BD4452FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0712be9bd4452fd9(regime);
                    bencher.iter(|| rust_0712be9bd4452fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0712BE9BD4452FD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0712be9bd4452fd9(regime);
                    bencher.iter(|| reference_0712be9bd4452fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1501C56C7B632605.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1501c56c7b632605(regime);
                    bencher.iter(|| native_1501c56c7b632605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1501C56C7B632605.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1501c56c7b632605(regime);
                    bencher.iter(|| rust_1501c56c7b632605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1501C56C7B632605.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1501c56c7b632605(regime);
                    bencher.iter(|| reference_1501c56c7b632605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_502A1EAC526A66AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_502a1eac526a66aa(regime);
                    bencher.iter(|| native_502a1eac526a66aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_502A1EAC526A66AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_502a1eac526a66aa(regime);
                    bencher.iter(|| rust_502a1eac526a66aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_502A1EAC526A66AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_502a1eac526a66aa(regime);
                    bencher.iter(|| reference_502a1eac526a66aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81708071B9967615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81708071b9967615(regime);
                    bencher.iter(|| native_81708071b9967615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81708071B9967615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81708071b9967615(regime);
                    bencher.iter(|| rust_81708071b9967615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81708071B9967615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81708071b9967615(regime);
                    bencher.iter(|| reference_81708071b9967615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B05E666A4E8DDE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b05e666a4e8dde3(regime);
                    bencher.iter(|| native_6b05e666a4e8dde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B05E666A4E8DDE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b05e666a4e8dde3(regime);
                    bencher.iter(|| rust_6b05e666a4e8dde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B05E666A4E8DDE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b05e666a4e8dde3(regime);
                    bencher.iter(|| reference_6b05e666a4e8dde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89F1B83A87865FF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89f1b83a87865ff1(regime);
                    bencher.iter(|| native_89f1b83a87865ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89F1B83A87865FF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89f1b83a87865ff1(regime);
                    bencher.iter(|| rust_89f1b83a87865ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89F1B83A87865FF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89f1b83a87865ff1(regime);
                    bencher.iter(|| reference_89f1b83a87865ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D43EF2BF07AE7B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d43ef2bf07ae7b8d(regime);
                    bencher.iter(|| native_d43ef2bf07ae7b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D43EF2BF07AE7B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d43ef2bf07ae7b8d(regime);
                    bencher.iter(|| rust_d43ef2bf07ae7b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D43EF2BF07AE7B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d43ef2bf07ae7b8d(regime);
                    bencher.iter(|| reference_d43ef2bf07ae7b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B75A971C324D18DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b75a971c324d18db(regime);
                    bencher.iter(|| native_b75a971c324d18db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B75A971C324D18DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b75a971c324d18db(regime);
                    bencher.iter(|| rust_b75a971c324d18db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B75A971C324D18DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b75a971c324d18db(regime);
                    bencher.iter(|| reference_b75a971c324d18db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9CBF0D51BDFA8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9cbf0d51bdfa8a5(regime);
                    bencher.iter(|| native_e9cbf0d51bdfa8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9CBF0D51BDFA8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9cbf0d51bdfa8a5(regime);
                    bencher.iter(|| rust_e9cbf0d51bdfa8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9CBF0D51BDFA8A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9cbf0d51bdfa8a5(regime);
                    bencher.iter(|| reference_e9cbf0d51bdfa8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_578686757136DF27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_578686757136df27(regime);
                    bencher.iter(|| native_578686757136df27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_578686757136DF27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_578686757136df27(regime);
                    bencher.iter(|| rust_578686757136df27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_578686757136DF27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_578686757136df27(regime);
                    bencher.iter(|| reference_578686757136df27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2CF3A777F2A2822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2cf3a777f2a2822(regime);
                    bencher.iter(|| native_b2cf3a777f2a2822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2CF3A777F2A2822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2cf3a777f2a2822(regime);
                    bencher.iter(|| rust_b2cf3a777f2a2822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2CF3A777F2A2822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2cf3a777f2a2822(regime);
                    bencher.iter(|| reference_b2cf3a777f2a2822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AED11A69C41FF55B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aed11a69c41ff55b(regime);
                    bencher.iter(|| native_aed11a69c41ff55b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AED11A69C41FF55B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aed11a69c41ff55b(regime);
                    bencher.iter(|| rust_aed11a69c41ff55b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AED11A69C41FF55B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aed11a69c41ff55b(regime);
                    bencher.iter(|| reference_aed11a69c41ff55b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7B874ED97F18B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7b874ed97f18b63(regime);
                    bencher.iter(|| native_e7b874ed97f18b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7B874ED97F18B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7b874ed97f18b63(regime);
                    bencher.iter(|| rust_e7b874ed97f18b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7B874ED97F18B63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7b874ed97f18b63(regime);
                    bencher.iter(|| reference_e7b874ed97f18b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3717DA6367A0C07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3717da6367a0c07(regime);
                    bencher.iter(|| native_a3717da6367a0c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3717DA6367A0C07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3717da6367a0c07(regime);
                    bencher.iter(|| rust_a3717da6367a0c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3717DA6367A0C07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3717da6367a0c07(regime);
                    bencher.iter(|| reference_a3717da6367a0c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86918CC1129803FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86918cc1129803fe(regime);
                    bencher.iter(|| native_86918cc1129803fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86918CC1129803FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86918cc1129803fe(regime);
                    bencher.iter(|| rust_86918cc1129803fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86918CC1129803FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86918cc1129803fe(regime);
                    bencher.iter(|| reference_86918cc1129803fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C136D5FD46C80131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c136d5fd46c80131(regime);
                    bencher.iter(|| native_c136d5fd46c80131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C136D5FD46C80131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c136d5fd46c80131(regime);
                    bencher.iter(|| rust_c136d5fd46c80131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C136D5FD46C80131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c136d5fd46c80131(regime);
                    bencher.iter(|| reference_c136d5fd46c80131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD66CB193A2FB87F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd66cb193a2fb87f(regime);
                    bencher.iter(|| native_bd66cb193a2fb87f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD66CB193A2FB87F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd66cb193a2fb87f(regime);
                    bencher.iter(|| rust_bd66cb193a2fb87f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD66CB193A2FB87F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd66cb193a2fb87f(regime);
                    bencher.iter(|| reference_bd66cb193a2fb87f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_835C61BAF07264B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_835c61baf07264b5(regime);
                    bencher.iter(|| native_835c61baf07264b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_835C61BAF07264B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_835c61baf07264b5(regime);
                    bencher.iter(|| rust_835c61baf07264b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_835C61BAF07264B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_835c61baf07264b5(regime);
                    bencher.iter(|| reference_835c61baf07264b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD9377DD9EBEB64B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd9377dd9ebeb64b(regime);
                    bencher.iter(|| native_cd9377dd9ebeb64b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD9377DD9EBEB64B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd9377dd9ebeb64b(regime);
                    bencher.iter(|| rust_cd9377dd9ebeb64b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD9377DD9EBEB64B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd9377dd9ebeb64b(regime);
                    bencher.iter(|| reference_cd9377dd9ebeb64b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98B3CECF30D0B2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98b3cecf30d0b2fb(regime);
                    bencher.iter(|| native_98b3cecf30d0b2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98B3CECF30D0B2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98b3cecf30d0b2fb(regime);
                    bencher.iter(|| rust_98b3cecf30d0b2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98B3CECF30D0B2FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98b3cecf30d0b2fb(regime);
                    bencher.iter(|| reference_98b3cecf30d0b2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E237A10FF155A5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e237a10ff155a5d(regime);
                    bencher.iter(|| native_3e237a10ff155a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E237A10FF155A5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e237a10ff155a5d(regime);
                    bencher.iter(|| rust_3e237a10ff155a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E237A10FF155A5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e237a10ff155a5d(regime);
                    bencher.iter(|| reference_3e237a10ff155a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16768D3A62E35595.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16768d3a62e35595(regime);
                    bencher.iter(|| native_16768d3a62e35595(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16768D3A62E35595.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16768d3a62e35595(regime);
                    bencher.iter(|| rust_16768d3a62e35595(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16768D3A62E35595.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16768d3a62e35595(regime);
                    bencher.iter(|| reference_16768d3a62e35595(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9719A08BDFBAC293 , RUST_9719A08BDFBAC293 , REFERENCE_9719A08BDFBAC293 , NATIVE_38AC0B95E38C72A5 , RUST_38AC0B95E38C72A5 , REFERENCE_38AC0B95E38C72A5 , RUST_0F85B38CCA2F2C35 , REFERENCE_0F85B38CCA2F2C35 , RUST_233ACFCFB1C296D6 , REFERENCE_233ACFCFB1C296D6 , NATIVE_45A8D5507A16BDE4 , RUST_45A8D5507A16BDE4 , REFERENCE_45A8D5507A16BDE4 , NATIVE_E2506896B800A748 , RUST_E2506896B800A748 , REFERENCE_E2506896B800A748 , NATIVE_5E099EA1E63B463D , RUST_5E099EA1E63B463D , REFERENCE_5E099EA1E63B463D , NATIVE_9AF1B6F5DD02CEEA , RUST_9AF1B6F5DD02CEEA , REFERENCE_9AF1B6F5DD02CEEA , NATIVE_E1BB99AE2BF0D2B5 , RUST_E1BB99AE2BF0D2B5 , REFERENCE_E1BB99AE2BF0D2B5 , NATIVE_A5CA1584225185BF , RUST_A5CA1584225185BF , REFERENCE_A5CA1584225185BF , RUST_0712BE9BD4452FD9 , REFERENCE_0712BE9BD4452FD9 , NATIVE_1501C56C7B632605 , RUST_1501C56C7B632605 , REFERENCE_1501C56C7B632605 , NATIVE_502A1EAC526A66AA , RUST_502A1EAC526A66AA , REFERENCE_502A1EAC526A66AA , NATIVE_81708071B9967615 , RUST_81708071B9967615 , REFERENCE_81708071B9967615 , NATIVE_6B05E666A4E8DDE3 , RUST_6B05E666A4E8DDE3 , REFERENCE_6B05E666A4E8DDE3 , NATIVE_89F1B83A87865FF1 , RUST_89F1B83A87865FF1 , REFERENCE_89F1B83A87865FF1 , NATIVE_D43EF2BF07AE7B8D , RUST_D43EF2BF07AE7B8D , REFERENCE_D43EF2BF07AE7B8D , NATIVE_B75A971C324D18DB , RUST_B75A971C324D18DB , REFERENCE_B75A971C324D18DB , NATIVE_E9CBF0D51BDFA8A5 , RUST_E9CBF0D51BDFA8A5 , REFERENCE_E9CBF0D51BDFA8A5 , NATIVE_578686757136DF27 , RUST_578686757136DF27 , REFERENCE_578686757136DF27 , NATIVE_B2CF3A777F2A2822 , RUST_B2CF3A777F2A2822 , REFERENCE_B2CF3A777F2A2822 , NATIVE_AED11A69C41FF55B , RUST_AED11A69C41FF55B , REFERENCE_AED11A69C41FF55B , NATIVE_E7B874ED97F18B63 , RUST_E7B874ED97F18B63 , REFERENCE_E7B874ED97F18B63 , NATIVE_A3717DA6367A0C07 , RUST_A3717DA6367A0C07 , REFERENCE_A3717DA6367A0C07 , NATIVE_86918CC1129803FE , RUST_86918CC1129803FE , REFERENCE_86918CC1129803FE , NATIVE_C136D5FD46C80131 , RUST_C136D5FD46C80131 , REFERENCE_C136D5FD46C80131 , NATIVE_BD66CB193A2FB87F , RUST_BD66CB193A2FB87F , REFERENCE_BD66CB193A2FB87F , NATIVE_835C61BAF07264B5 , RUST_835C61BAF07264B5 , REFERENCE_835C61BAF07264B5 , NATIVE_CD9377DD9EBEB64B , RUST_CD9377DD9EBEB64B , REFERENCE_CD9377DD9EBEB64B , NATIVE_98B3CECF30D0B2FB , RUST_98B3CECF30D0B2FB , REFERENCE_98B3CECF30D0B2FB , NATIVE_3E237A10FF155A5D , RUST_3E237A10FF155A5D , REFERENCE_3E237A10FF155A5D , NATIVE_16768D3A62E35595 , RUST_16768D3A62E35595 , REFERENCE_16768D3A62E35595] , } , } ,);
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
