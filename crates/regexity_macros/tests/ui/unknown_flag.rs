//! A flag identifier the macro does not know. This one is `syn`'s own span, so
//! it underlines the flag rather than the pattern.
use regexity::regex;

regex!(Bogus, r"a", ignore_kase);

fn main() {}
