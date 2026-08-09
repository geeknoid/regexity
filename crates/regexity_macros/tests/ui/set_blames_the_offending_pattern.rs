//! A set reports *that* a pattern was rejected, not which one. The macro finds
//! the culprit by re-running the build over each pattern alone, so the underline
//! must fall on the third literal here and not on the first or on the whole
//! invocation.
use regexity::regex_set;

regex_set!(Mixed, [r"fine", r"also fine", r"foo(bar", r"fine too"]);

fn main() {}
