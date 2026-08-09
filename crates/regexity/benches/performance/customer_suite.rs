// Customer-level end-to-end benchmarks with identical regex-crate controls.
//
// Included by benches/performance.rs and the customer parity tests.
// Each scenario uses short and long haystacks to cover per-call overhead
// and throughput. Controls must perform the same job as regexity.

use std::io::Cursor;
use std::io::Write;

use std::fmt::Write as _;
use std::sync::OnceLock;

use regexity::{Pushable as _, Regex, RegexSet, regex, regex_set};

#[path = "../corpus/scenario.rs"]
pub(crate) mod benchmark_scenario;

#[cfg(have_re2)]
use benchmark_scenario::Re2;
use benchmark_scenario::{ComparisonScenario, EngineArm, RE2_UNAVAILABLE, Scenario};

// ----- patterns -------------------------------------------------------------

regex! {LogLine, r#"^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#, multi_line}
regex! {Email, r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"}
regex! {Uuid, r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"}
regex! {Url, r"^https?://[a-zA-Z0-9.-]+(?::\d+)?(?:/[^\s?#]*)?$"}
regex! {Token, r"[A-Za-z_][A-Za-z0-9_]*"}
regex! {Template, r"\{\{\s*(\w+)\s*\}\}"}
regex! {Csv, r"\s*,\s*"}
regex! {Secret, r"[A-Za-z0-9+/]{32}", push}

regex_set! {Routes, [
    r"^/api/v1/users/\d+$",
    r"^/api/v1/users/\d+/posts$",
    r"^/api/v1/posts/[0-9a-f]{8}$",
    r"^/api/v1/search\?q=.*$",
    r"^/static/[\w./-]+\.(?:css|js|png|svg)$",
    r"^/health$",
    r"^/metrics$",
    r"^/admin/[\w/]+$",
]}

/// The equivalent `regex`-crate matchers, compiled once.
///
/// Compilation is deliberately outside the measured closure: this suite
/// compares *matching*, and a runtime engine paying its compilation cost inside
/// the timing loop would be a rigged comparison in our favour.
struct Control {
    log_line: regex::Regex,
    email: regex::Regex,
    uuid: regex::Regex,
    url: regex::Regex,
    token: regex::Regex,
    template: regex::Regex,
    csv: regex::Regex,
    secret: regex::Regex,
    routes: regex::RegexSet,
}

fn control() -> &'static Control {
    static CONTROL: OnceLock<Control> = OnceLock::new();
    CONTROL.get_or_init(|| Control {
        log_line: regex::Regex::new(
            r#"(?m)^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#,
        )
        .unwrap(),
        email: regex::Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap(),
        uuid: regex::Regex::new(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
            .unwrap(),
        url: regex::Regex::new(r"^https?://[a-zA-Z0-9.-]+(?::\d+)?(?:/[^\s?#]*)?$").unwrap(),
        token: regex::Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").unwrap(),
        template: regex::Regex::new(r"\{\{\s*(\w+)\s*\}\}").unwrap(),
        csv: regex::Regex::new(r"\s*,\s*").unwrap(),
        secret: regex::Regex::new(r"[A-Za-z0-9+/]{32}").unwrap(),
        routes: regex::RegexSet::new([
            r"^/api/v1/users/\d+$",
            r"^/api/v1/users/\d+/posts$",
            r"^/api/v1/posts/[0-9a-f]{8}$",
            r"^/api/v1/search\?q=.*$",
            r"^/static/[\w./-]+\.(?:css|js|png|svg)$",
            r"^/health$",
            r"^/metrics$",
            r"^/admin/[\w/]+$",
        ])
        .unwrap(),
    })
}

// ----- inputs ---------------------------------------------------------------

macro_rules! corpus {
    ($name:ident, $build:expr) => {
        fn $name() -> &'static str {
            static CELL: OnceLock<String> = OnceLock::new();
            CELL.get_or_init($build)
        }
    };
    ($name:ident, $n:literal x $line:expr) => {
        corpus!($name, || {
            let mut s = String::new();
            for i in 0..$n {
                let _ = writeln!(s, "{}", $line(i));
            }
            s
        });
    };
}

const LOG: &str = r#"127.0.0.1 alice [10/Oct/2024:13:55:36 -0700] "GET /index.html" 200 2326"#;

corpus!(logs_short, || format!("{LOG}\n"));
corpus!(logs_long, 4000 x |_i: usize| LOG);

corpus!(emails_short, || "user.name+tag@example.co.uk".to_owned());
// No dot in the domain, so the whole 400-byte local part is scanned and then
// rejected: the expensive shape of a validation failure, not the cheap one.
corpus!(emails_long, || "a".repeat(400) + "@examplecom");
corpus!(uuid_short, || "3f2504e0-4f89-41d3-9a0c-0305e82c3301"
    .to_owned());
corpus!(uuid_bad, || "3f2504e0-4f89-41d3-9a0c-0305e82c330"
    .to_owned());
corpus!(url_short, || "https://example.com:8443/a/b/c.html"
    .to_owned());

corpus!(source_short, || "let total = count + 1;".to_owned());
corpus!(source_long, 8000 x |i: usize| format!(
    "let value_{i} = compute(input_{i}, offset);"
));

corpus!(template_short, || {
    "Hello {{ name }}, you have {{ count }} messages.".to_owned()
});
corpus!(template_long, 4000 x |_i: usize| "Dear {{ name }}: your {{ item }} ships on {{ date }}.");

corpus!(csv_short, || "alpha, beta,gamma , delta".to_owned());
corpus!(csv_long, || {
    let mut s = String::new();
    for i in 0..6000 {
        let _ = write!(s, "field{i}, ");
    }
    s
});

// Redaction over a log stream, at three sizes an order of magnitude apart.
// One size cannot distinguish a per-call constant from a per-byte cost, and the
// streaming arm's whole claim is about the constant staying constant.
macro_rules! stream_corpus {
    ($name:ident, $lines:literal) => {
        corpus!($name, || {
            let mut s = String::new();
            for i in 0..$lines {
                // Every eighth line carries a 32-character secret to redact;
                // the rest are ordinary traffic the scan must still cross.
                if i % 8 == 0 {
                    let _ = writeln!(s, "{i} auth token=abcdefghijklmnopqrstuvwxyz012345 ok");
                } else {
                    let _ = writeln!(s, "{i} request path=/api/v1/items/{i} status=200");
                }
            }
            s
        });
    };
}

stream_corpus!(stream_100, 100);
stream_corpus!(stream_10k, 10_000);
stream_corpus!(stream_400k, 400_000);

corpus!(route_short, || "/api/v1/users/4711/posts".to_owned());
corpus!(route_miss, || "/does/not/match/anything/at/all".to_owned());

// ----- scenarios ------------------------------------------------------------

pub(crate) static SCENARIOS: &[Scenario] = &[
    // The streaming surface: `io::replace_all` reads the input in
    // `DEFAULT_BLOCK_SIZE` blocks and never holds more than that, while the
    // `regex`-crate arm does the same replacement over the whole buffer at
    // once. Both return the output length, so the harness's equality assertion
    // is a real cross-engine check that chunking changed no answer.
    Scenario {
        name: "redact-stream/100",
        group: "Streaming redaction",
        about: "io::replace_all over 100 log lines",
        size: "100 lines",
        input: stream_100,
        ours: redact_streamed,
        theirs: redact_buffered,
    },
    Scenario {
        name: "redact-stream/10k",
        group: "Streaming redaction",
        about: "io::replace_all over 10,000 log lines",
        size: "10k lines",
        input: stream_10k,
        ours: redact_streamed,
        theirs: redact_buffered,
    },
    Scenario {
        name: "redact-stream/400k",
        group: "Streaming redaction",
        about: "io::replace_all over 400,000 log lines",
        size: "400k lines",
        input: stream_400k,
        ours: redact_streamed,
        theirs: redact_buffered,
    },
    Scenario {
        name: "log-extract/short",
        group: "Log-line field extraction",
        about: "captures over one access-log line",
        size: "short",
        input: logs_short,
        ours: |h| LogLine.captures_iter(h).map(|c| c.len()).sum(),
        theirs: |h| control().log_line.captures_iter(h).map(|c| c.len()).sum(),
    },
    Scenario {
        name: "log-extract/long",
        group: "Log-line field extraction",
        about: "captures over 4000 access-log lines",
        size: "long",
        input: logs_long,
        ours: |h| LogLine.captures_iter(h).map(|c| c.len()).sum(),
        theirs: |h| control().log_line.captures_iter(h).map(|c| c.len()).sum(),
    },
    Scenario {
        name: "validate-email/accept",
        group: "Input validation",
        about: "is_match on a valid address",
        size: "short",
        input: emails_short,
        ours: |h| usize::from(Email.is_match(h)),
        theirs: |h| usize::from(control().email.is_match(h)),
    },
    Scenario {
        name: "validate-email/reject",
        group: "Input validation",
        about: "is_match rejecting a 400-byte address whose domain has no dot",
        size: "long",
        input: emails_long,
        ours: |h| usize::from(Email.is_match(h)),
        theirs: |h| usize::from(control().email.is_match(h)),
    },
    Scenario {
        name: "validate-uuid/accept",
        group: "Input validation",
        about: "is_match on a well-formed UUID",
        size: "short",
        input: uuid_short,
        ours: |h| usize::from(Uuid.is_match(h)),
        theirs: |h| usize::from(control().uuid.is_match(h)),
    },
    Scenario {
        name: "validate-uuid/reject",
        group: "Input validation",
        about: "is_match on a UUID one character short",
        size: "short",
        input: uuid_bad,
        ours: |h| usize::from(Uuid.is_match(h)),
        theirs: |h| usize::from(control().uuid.is_match(h)),
    },
    Scenario {
        name: "validate-url/accept",
        group: "Input validation",
        about: "is_match on an absolute URL with port and path",
        size: "short",
        input: url_short,
        ours: |h| usize::from(Url.is_match(h)),
        theirs: |h| usize::from(control().url.is_match(h)),
    },
    Scenario {
        name: "tokenise/short",
        group: "Tokenising",
        about: "find_iter over one line of source",
        size: "short",
        input: source_short,
        ours: |h| Token.find_iter(h).count(),
        theirs: |h| control().token.find_iter(h).count(),
    },
    Scenario {
        name: "tokenise/long",
        group: "Tokenising",
        about: "find_iter over 8000 lines of source",
        size: "long",
        input: source_long,
        ours: |h| Token.find_iter(h).count(),
        theirs: |h| control().token.find_iter(h).count(),
    },
    Scenario {
        name: "template/short",
        group: "Search-and-replace templating",
        about: "replace_all over one sentence",
        size: "short",
        input: template_short,
        ours: |h| Template.replace_all(h, "<$1>").len(),
        theirs: |h| control().template.replace_all(h, "<$1>").len(),
    },
    Scenario {
        name: "template/long",
        group: "Search-and-replace templating",
        about: "replace_all over 4000 lines",
        size: "long",
        input: template_long,
        ours: |h| Template.replace_all(h, "<$1>").len(),
        theirs: |h| control().template.replace_all(h, "<$1>").len(),
    },
    Scenario {
        name: "split/short",
        group: "Field splitting",
        about: "split one comma-separated record",
        size: "short",
        input: csv_short,
        ours: |h| Csv.split(h).count(),
        theirs: |h| control().csv.split(h).count(),
    },
    Scenario {
        name: "split/long",
        group: "Field splitting",
        about: "split 6000 comma-separated fields",
        size: "long",
        input: csv_long,
        ours: |h| Csv.split(h).count(),
        theirs: |h| control().csv.split(h).count(),
    },
    Scenario {
        name: "route/hit",
        group: "Request routing",
        about: "RegexSet of 8 rules against a matching path",
        size: "short",
        input: route_short,
        ours: |h| Routes.matches(h).iter().count(),
        theirs: |h| control().routes.matches(h).iter().count(),
    },
    Scenario {
        name: "route/miss",
        group: "Request routing",
        about: "RegexSet of 8 rules against a path matching none of them",
        size: "short",
        input: route_miss,
        ours: |h| Routes.matches(h).iter().count(),
        theirs: |h| control().routes.matches(h).iter().count(),
    },
];

// ----- non-UTF-8 scanning ---------------------------------------------------
//
// Separate from `SCENARIOS` because the arms take `&[u8]`, not `&str`.

regexity::regex! {Magic, r"\x89PNG\r\n\x1a\n", bytes}

/// A binary buffer with a PNG signature buried in it.
/// Redact every secret while reading the input in bounded-size blocks.
fn redact_streamed(h: &str) -> usize {
    let mut pusher = Secret::pusher();
    let mut out: Vec<u8> = Vec::with_capacity(h.len());
    regexity::io::replace_all(
        &mut pusher,
        Cursor::new(h.as_bytes()),
        &mut out,
        "[REDACTED]",
    )
    .expect("in-memory io cannot fail");
    out.len()
}

/// The same job, the only way the `regex` crate can do it.
///
/// The reader and the writer are part of the work, not an unfair tax: this
/// suite's rule is that both arms do the *same job*, and the job is "redact a
/// stream". The `regex` crate has no streaming surface, so a caller reaches for
/// exactly this -- read it all in, replace, write it all out. That is the
/// comparison, and it is why the streaming arm's advantage is memory rather
/// than time. Charging our arm for the io while handing the control an
/// already-materialised `&str` would have measured two different jobs.
fn redact_buffered(h: &str) -> usize {
    use std::io::Read as _;

    let mut buf = String::with_capacity(h.len());
    let _ = Cursor::new(h.as_bytes())
        .read_to_string(&mut buf)
        .expect("in-memory io cannot fail");
    let mut out: Vec<u8> = Vec::with_capacity(h.len());
    Write::write_all(
        &mut out,
        control().secret.replace_all(&buf, "[REDACTED]").as_bytes(),
    )
    .expect("in-memory io cannot fail");
    out.len()
}

pub(crate) fn binary_haystack() -> &'static [u8] {
    static CELL: OnceLock<Vec<u8>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut v: Vec<u8> = (0..64u32 * 1024).map(|i| (i % 251) as u8).collect();
        v.splice(48 * 1024..48 * 1024, *b"\x89PNG\r\n\x1a\n");
        v
    })
}

/// This crate's arm for the binary scan.
#[must_use]
pub(crate) fn bytes_ours(h: &[u8]) -> usize {
    Magic.count(h)
}

/// The `regex` crate's arm for the binary scan.
#[must_use]
pub(crate) fn bytes_theirs(h: &[u8]) -> usize {
    static CELL: OnceLock<regex::bytes::Regex> = OnceLock::new();
    #[expect(
        clippy::trivial_regex,
        reason = "a literal is exactly the workload being measured"
    )]
    CELL.get_or_init(|| regex::bytes::Regex::new(r"(?-u)\x89PNG\r\n\x1a\n").unwrap())
        .find_iter(h)
        .count()
}

/// The PCRE2 (JIT) arm for the binary scan.
#[must_use]
pub(crate) fn bytes_pcre2(h: &[u8]) -> usize {
    static CELL: OnceLock<pcre2::bytes::Regex> = OnceLock::new();
    let regex = CELL.get_or_init(|| {
        pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .build(r"\x89PNG\r\n\x1a\n")
            .unwrap()
    });
    let mut count = 0;
    for matched in regex.find_iter(h) {
        let _ = matched.expect("PCRE2 match");
        count += 1;
    }
    count
}

/// The RE2 arm for the binary scan (Latin-1 byte mode).
#[cfg(have_re2)]
#[must_use]
pub(crate) fn bytes_re2(h: &[u8]) -> usize {
    static CELL: OnceLock<Re2> = OnceLock::new();
    let regex = CELL.get_or_init(|| Re2::compile(r"\x89PNG\r\n\x1a\n", false, false).unwrap());
    let mut total = 0;
    let mut at = 0;
    while let Some((start, end, _)) = regex.match_at(h, at) {
        total += 1;
        let next = if end > at.max(start) {
            end
        } else if at < h.len() {
            at + 1
        } else {
            break;
        };
        at = next;
    }
    total
}

// ----- PCRE2 and RE2 comparison arms for customer scenarios -----------------

struct Pcre2Control {
    log_line: pcre2::bytes::Regex,
    email: pcre2::bytes::Regex,
    uuid: pcre2::bytes::Regex,
    url: pcre2::bytes::Regex,
    token: pcre2::bytes::Regex,
    template: pcre2::bytes::Regex,
    csv: pcre2::bytes::Regex,
    secret: pcre2::bytes::Regex,
}

fn compile_pcre2(pattern: &str, multi_line: bool) -> pcre2::bytes::Regex {
    pcre2::bytes::RegexBuilder::new()
        .jit(true)
        .utf(true)
        .ucp(true)
        .multi_line(multi_line)
        .build(pattern)
        .unwrap()
}

fn pcre2_control() -> &'static Pcre2Control {
    static CONTROL: OnceLock<Pcre2Control> = OnceLock::new();
    CONTROL.get_or_init(|| Pcre2Control {
        log_line: compile_pcre2(
            r#"^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#,
            true,
        ),
        email: compile_pcre2(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$", false),
        uuid: compile_pcre2(
            r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
            false,
        ),
        url: compile_pcre2(
            r"^https?://[a-zA-Z0-9.-]+(?::\d+)?(?:/[^\s?#]*)?$",
            false,
        ),
        token: compile_pcre2(r"[A-Za-z_][A-Za-z0-9_]*", false),
        template: compile_pcre2(r"\{\{\s*(\w+)\s*\}\}", false),
        csv: compile_pcre2(r"\s*,\s*", false),
        secret: compile_pcre2(r"[A-Za-z0-9+/]{32}", false),
    })
}

fn redact_pcre2(h: &str) -> usize {
    use std::io::Read as _;

    let mut buf = Vec::with_capacity(h.len());
    let _ = Cursor::new(h.as_bytes())
        .read_to_end(&mut buf)
        .expect("in-memory io cannot fail");
    let mut out: Vec<u8> = Vec::with_capacity(buf.len());
    let mut last = 0;
    for matched in pcre2_control().secret.find_iter(&buf) {
        let matched = matched.expect("PCRE2 match");
        out.extend_from_slice(&buf[last..matched.start()]);
        out.extend_from_slice(b"[REDACTED]");
        last = matched.end();
    }
    out.extend_from_slice(&buf[last..]);
    out.len()
}

fn log_extract_pcre2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &pcre2_control().log_line;
    let mut locations = regex.capture_locations();
    let mut total = 0;
    let mut at = 0;
    while let Ok(Some(matched)) = regex.captures_read_at(&mut locations, bytes, at) {
        total += (0..locations.len())
            .filter(|&group| locations.get(group).is_some())
            .count();
        if matched.end() > at {
            at = matched.end();
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    total
}

fn validate_email_pcre2(h: &str) -> usize {
    usize::from(pcre2_control().email.is_match(h.as_bytes()).unwrap())
}

fn validate_uuid_pcre2(h: &str) -> usize {
    usize::from(pcre2_control().uuid.is_match(h.as_bytes()).unwrap())
}

fn validate_url_pcre2(h: &str) -> usize {
    usize::from(pcre2_control().url.is_match(h.as_bytes()).unwrap())
}

fn tokenise_pcre2(h: &str) -> usize {
    let mut count = 0;
    for matched in pcre2_control().token.find_iter(h.as_bytes()) {
        let _ = matched.expect("PCRE2 match");
        count += 1;
    }
    count
}

fn template_pcre2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &pcre2_control().template;
    let mut locations = regex.capture_locations();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    let mut last = 0;
    while let Ok(Some(matched)) = regex.captures_read_at(&mut locations, bytes, at) {
        out.extend_from_slice(&bytes[last..matched.start()]);
        out.push(b'<');
        if let Some((start, end)) = locations.get(1) {
            out.extend_from_slice(&bytes[start..end]);
        }
        out.push(b'>');
        last = matched.end();
        if matched.end() > at {
            at = matched.end();
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    out.extend_from_slice(&bytes[last..]);
    out.len()
}

fn split_pcre2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let mut pieces = 1usize;
    for matched in pcre2_control().csv.find_iter(bytes) {
        let _ = matched.expect("PCRE2 match");
        pieces += 1;
    }
    pieces
}

#[cfg(have_re2)]
struct Re2Control {
    log_line: Re2,
    email: Re2,
    uuid: Re2,
    url: Re2,
    token: Re2,
    template: Re2,
    csv: Re2,
    secret: Re2,
}

#[cfg(have_re2)]
fn re2_control() -> &'static Re2Control {
    static CONTROL: OnceLock<Re2Control> = OnceLock::new();
    CONTROL.get_or_init(|| Re2Control {
        log_line: Re2::compile(
            r#"(?m)^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#,
            false,
            true,
        )
        .unwrap(),
        email: Re2::compile(
            r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$",
            false,
            true,
        )
        .unwrap(),
        uuid: Re2::compile(
            r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
            false,
            true,
        )
        .unwrap(),
        url: Re2::compile(
            r"^https?://[a-zA-Z0-9.-]+(?::\d+)?(?:/[^\s?#]*)?$",
            false,
            true,
        )
        .unwrap(),
        token: Re2::compile(r"[A-Za-z_][A-Za-z0-9_]*", false, true).unwrap(),
        template: Re2::compile(r"\{\{\s*(\w+)\s*\}\}", false, true).unwrap(),
        csv: Re2::compile(r"\s*,\s*", false, true).unwrap(),
        secret: Re2::compile(r"[A-Za-z0-9+/]{32}", false, true).unwrap(),
    })
}

#[cfg(have_re2)]
fn redact_re2(h: &str) -> usize {
    use std::io::Read as _;

    let mut buf = Vec::with_capacity(h.len());
    let _ = Cursor::new(h.as_bytes())
        .read_to_end(&mut buf)
        .expect("in-memory io cannot fail");
    let regex = &re2_control().secret;
    let mut out: Vec<u8> = Vec::with_capacity(buf.len());
    let mut at = 0;
    let mut last = 0;
    while let Some((start, end, _)) = regex.match_at(&buf, at) {
        out.extend_from_slice(&buf[last..start]);
        out.extend_from_slice(b"[REDACTED]");
        last = end;
        if end > at.max(start) {
            at = end;
        } else if at < buf.len() {
            at += 1;
        } else {
            break;
        }
    }
    out.extend_from_slice(&buf[last..]);
    out.len()
}

#[cfg(have_re2)]
fn log_extract_re2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &re2_control().log_line;
    let mut total = 0;
    let mut at = 0;
    while let Some((start, end, groups)) = regex.match_at(bytes, at) {
        total += 1 + groups.iter().filter(|group| group.is_some()).count();
        if end > at.max(start) {
            at = end;
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    total
}

#[cfg(have_re2)]
fn validate_email_re2(h: &str) -> usize {
    usize::from(re2_control().email.is_match(h.as_bytes()))
}

#[cfg(have_re2)]
fn validate_uuid_re2(h: &str) -> usize {
    usize::from(re2_control().uuid.is_match(h.as_bytes()))
}

#[cfg(have_re2)]
fn validate_url_re2(h: &str) -> usize {
    usize::from(re2_control().url.is_match(h.as_bytes()))
}

#[cfg(have_re2)]
fn tokenise_re2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &re2_control().token;
    let mut total = 0;
    let mut at = 0;
    while let Some((start, end, _)) = regex.match_at(bytes, at) {
        total += 1;
        if end > at.max(start) {
            at = end;
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    total
}

#[cfg(have_re2)]
fn template_re2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &re2_control().template;
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    let mut last = 0;
    while let Some((start, end, groups)) = regex.match_at(bytes, at) {
        out.extend_from_slice(&bytes[last..start]);
        out.push(b'<');
        if let Some((g_start, g_end)) = groups.first().copied().flatten() {
            out.extend_from_slice(&bytes[g_start..g_end]);
        }
        out.push(b'>');
        last = end;
        if end > at.max(start) {
            at = end;
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    out.extend_from_slice(&bytes[last..]);
    out.len()
}

#[cfg(have_re2)]
fn split_re2(h: &str) -> usize {
    let bytes = h.as_bytes();
    let regex = &re2_control().csv;
    let mut pieces = 1usize;
    let mut at = 0;
    while let Some((start, end, _)) = regex.match_at(bytes, at) {
        pieces += 1;
        if end > at.max(start) {
            at = end;
        } else if at < bytes.len() {
            at += 1;
        } else {
            break;
        }
    }
    pieces
}

const PCRE2_NO_REGEX_SET: &str = "PCRE2 has no multi-pattern RegexSet API.";
#[cfg(have_re2)]
const RE2_NO_REGEX_SET: &str = "RE2 benchmark shim does not wrap RE2::Set.";

#[cfg(have_re2)]
const fn customer_re2(arm: fn(&str) -> usize) -> EngineArm {
    EngineArm::Supported(arm)
}

#[cfg(not(have_re2))]
const fn customer_re2(_arm: fn(&str) -> usize) -> EngineArm {
    EngineArm::Unsupported(RE2_UNAVAILABLE)
}

#[cfg(not(have_re2))]
fn unused_re2(_h: &str) -> usize {
    unreachable!("RE2 is not compiled in this build")
}

#[cfg(have_re2)]
macro_rules! re2_customer_arm {
    ($arm:ident) => {
        customer_re2($arm)
    };
}

#[cfg(not(have_re2))]
macro_rules! re2_customer_arm {
    ($arm:ident) => {
        customer_re2(unused_re2)
    };
}

#[cfg(have_re2)]
const ROUTE_RE2_ARM: EngineArm = EngineArm::Unsupported(RE2_NO_REGEX_SET);
#[cfg(not(have_re2))]
const ROUTE_RE2_ARM: EngineArm = EngineArm::Unsupported(RE2_UNAVAILABLE);

pub(crate) static CUSTOMER_COMPARISON_SCENARIOS: &[ComparisonScenario] = &[
    ComparisonScenario {
        name: "redact-stream/100",
        pcre2: EngineArm::Supported(redact_pcre2),
        re2: re2_customer_arm!(redact_re2),
    },
    ComparisonScenario {
        name: "redact-stream/10k",
        pcre2: EngineArm::Supported(redact_pcre2),
        re2: re2_customer_arm!(redact_re2),
    },
    ComparisonScenario {
        name: "redact-stream/400k",
        pcre2: EngineArm::Supported(redact_pcre2),
        re2: re2_customer_arm!(redact_re2),
    },
    ComparisonScenario {
        name: "log-extract/short",
        pcre2: EngineArm::Supported(log_extract_pcre2),
        re2: re2_customer_arm!(log_extract_re2),
    },
    ComparisonScenario {
        name: "log-extract/long",
        pcre2: EngineArm::Supported(log_extract_pcre2),
        re2: re2_customer_arm!(log_extract_re2),
    },
    ComparisonScenario {
        name: "validate-email/accept",
        pcre2: EngineArm::Supported(validate_email_pcre2),
        re2: re2_customer_arm!(validate_email_re2),
    },
    ComparisonScenario {
        name: "validate-email/reject",
        pcre2: EngineArm::Supported(validate_email_pcre2),
        re2: re2_customer_arm!(validate_email_re2),
    },
    ComparisonScenario {
        name: "validate-uuid/accept",
        pcre2: EngineArm::Supported(validate_uuid_pcre2),
        re2: re2_customer_arm!(validate_uuid_re2),
    },
    ComparisonScenario {
        name: "validate-uuid/reject",
        pcre2: EngineArm::Supported(validate_uuid_pcre2),
        re2: re2_customer_arm!(validate_uuid_re2),
    },
    ComparisonScenario {
        name: "validate-url/accept",
        pcre2: EngineArm::Supported(validate_url_pcre2),
        re2: re2_customer_arm!(validate_url_re2),
    },
    ComparisonScenario {
        name: "tokenise/short",
        pcre2: EngineArm::Supported(tokenise_pcre2),
        re2: re2_customer_arm!(tokenise_re2),
    },
    ComparisonScenario {
        name: "tokenise/long",
        pcre2: EngineArm::Supported(tokenise_pcre2),
        re2: re2_customer_arm!(tokenise_re2),
    },
    ComparisonScenario {
        name: "template/short",
        pcre2: EngineArm::Supported(template_pcre2),
        re2: re2_customer_arm!(template_re2),
    },
    ComparisonScenario {
        name: "template/long",
        pcre2: EngineArm::Supported(template_pcre2),
        re2: re2_customer_arm!(template_re2),
    },
    ComparisonScenario {
        name: "split/short",
        pcre2: EngineArm::Supported(split_pcre2),
        re2: re2_customer_arm!(split_re2),
    },
    ComparisonScenario {
        name: "split/long",
        pcre2: EngineArm::Supported(split_pcre2),
        re2: re2_customer_arm!(split_re2),
    },
    ComparisonScenario {
        name: "route/hit",
        pcre2: EngineArm::Unsupported(PCRE2_NO_REGEX_SET),
        re2: ROUTE_RE2_ARM,
    },
    ComparisonScenario {
        name: "route/miss",
        pcre2: EngineArm::Unsupported(PCRE2_NO_REGEX_SET),
        re2: ROUTE_RE2_ARM,
    },
];
