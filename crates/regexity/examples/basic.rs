//! Run with `cargo run -p regexity --example basic`.

use regexity::{Regex, regex};

regex!(Entry, r"(?P<name>[a-z]+)=(?P<value>[0-9]+)");

fn main() {
    let input = "alice=42 bob=7";
    let captures = Entry.captures(input).expect("the first entry matches");
    assert_eq!(
        captures
            .name("name")
            .expect("the name participates")
            .as_str(),
        "alice"
    );
    assert_eq!(
        Entry
            .find_iter(input)
            .map(|found| found.as_str())
            .collect::<Vec<_>>(),
        ["alice=42", "bob=7"]
    );
    assert_eq!(Entry.count(input), 2);

    let output = Entry.replace_all(input, "${name}:${value}");
    assert_eq!(output, "alice:42 bob:7");
    println!("{output}");
}
