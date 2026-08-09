//! `push` is a streaming mode and a set has no single match to hold back, so
//! asking for it is a compile error rather than a missing method.
use regexity::regex_set;

regex_set!(Streamed, [r"a", r"b"], push);

fn main() {}
