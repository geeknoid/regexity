//! An unbalanced group: the error must land on the pattern literal, and must
//! carry the character offset the parser recorded.
use regexity::regex;

regex!(Unbalanced, r"foo(bar");

fn main() {}
