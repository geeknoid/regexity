//! Public replace split contracts.

use regexity::{Regex, regex};

regex!(MacroPhone, r"\d{3}-\d{4}");

regex!(Ws, r"\s+");

regex!(KvPair, r"(\w+)=(\w+)");

#[test]
fn replacement_forms_and_limits_preserve_unconsumed_input() {
    assert_eq!(Ws.replace_all("a  b\tc", "-"), "a-b-c");
    assert_eq!(Ws.replace("a b c", "-"), "a-b c");
    assert_eq!(KvPair.replace_all("x=1, y=2", "${2}:${1}"), "1:x, 2:y");
    assert_eq!(KvPair.replace_all("x=1", "$1 -> $2"), "x -> 1");
    assert_eq!(Ws.replace_all("a b", "$$"), "a$b");
    assert_eq!(Ws.split("a  b c").collect::<Vec<_>>(), vec!["a", "b", "c"]);
    assert_eq!(Ws.split("nospace").collect::<Vec<_>>(), vec!["nospace"]);
    assert_eq!(
        KvPair
            .replace_all("x=1, y=2", |c: &regexity::Captures| c
                .text(2)
                .unwrap_or("")
                .to_string())
            .into_owned(),
        "1, 2"
    );
    assert_eq!(
        Ws.find_iter("a  b c").next().map(|m| (m.start(), m.end())),
        Some((1, 3))
    );
    assert_eq!(KvPair.captures_iter("x=1, y=2").take(1).count(), 1);

    {
        assert_eq!(
            MacroPhone.replacen("555-1234 999-8888 111-2222", 2, "X"),
            "X X 111-2222"
        );
        assert_eq!(
            Ws.splitn("a b c d", 2).collect::<Vec<_>>(),
            vec!["a", "b c d"]
        );
    }
}
