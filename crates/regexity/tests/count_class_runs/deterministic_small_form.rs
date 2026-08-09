#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ProjectToken, r"\bsk-proj-[A-Za-z0-9_-]+\b");
regex!(GlobalToken, r"\bG_[A-Z_]+\b");
regex!(SlashRun, r"//+");
regex!(HyphenRun, r"[-]{3,}");
regex!(DotRun, r"\.{3,}");
regex!(ControlSet, r"[\n\r\t]");
regex!(PunctuationSet, r"[\._-]");
regex!(PathSet, r"[/\\ ]");
regex!(Comma, r",");
regex!(Colon, r":");
regex!(TerminalPunctuation, r"[.!?][\s]*$");

fn assert_parity<R: Regex>(regexity: &R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} {haystack:?}"
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{pattern:?} {haystack:?}"
    );
}

#[test]
fn boundary_prefixed_tail_preserves_thresholds_boundaries_and_greediness() {
    for haystack in [
        "",
        "sk-proj-",
        "sk-proj-a",
        "xsk-proj-a",
        "ésk-proj-a",
        "sk-proj-aé",
        "sk-proj-a-",
        "sk-proj-a--",
        "sk-proj-a sk-proj-b",
        "sk-proj-a_sk-proj-b",
        "sk-proj-0_A-z",
    ] {
        assert_parity(&ProjectToken, r"\bsk-proj-[A-Za-z0-9_-]+\b", haystack);
    }
}

#[test]
fn repeated_slashes_count_maximal_dense_and_adjacent_runs() {
    for haystack in [
        "",
        "/",
        "//",
        "///",
        "/x//y///z////",
        "//////",
        &format!("{}x{}", "/".repeat(256 * 1024), "//".repeat(64 * 1024)),
    ] {
        assert_parity(&SlashRun, r"//+", haystack);
    }
}

#[test]
fn byte_runs_preserve_maximal_greedy_matches() {
    for haystack in ["", "-", "---", "----", "--x---y------", "-x-x-x-x-"] {
        assert_parity(&HyphenRun, r"[-]{3,}", haystack);
    }
    for haystack in ["", ".", "...", "....", "..x...y......", ".x.x.x.x."] {
        assert_parity(&DotRun, r"\.{3,}", haystack);
    }
}

#[test]
fn boundary_ascii_class_tails_preserve_boundaries_and_greediness() {
    for haystack in [
        "",
        "G_",
        "G_A",
        "G_A_B",
        "xG_A",
        "éG_A",
        "G_Aé",
        "G_A G_B",
        "G_A_G_B",
        &format!("{} G_VALID", "_x".repeat(64 * 1024)),
    ] {
        assert_parity(&GlobalToken, r"\bG_[A-Z_]+\b", haystack);
    }
}

#[test]
fn small_byte_sets_preserve_priority_and_dense_counts() {
    macro_rules! check {
        ($regexity:expr, $pattern:expr, $haystacks:expr) => {
            for haystack in $haystacks {
                assert_parity($regexity, $pattern, haystack);
            }
        };
    }
    check!(
        &ControlSet,
        r"[\n\r\t]",
        ["", "abc", "\n\r\t", "a\nb\rc\td", "\n\n\n"]
    );
    check!(
        &PunctuationSet,
        r"[\._-]",
        ["", "abc", "._-", "a.b_c-d", "._-._-"]
    );
    check!(
        &PathSet,
        r"[/\\ ]",
        ["", "abc", "/\\ ", "a/b\\c d", "   ///\\\\"]
    );
    check!(&Comma, r",", ["", "abc", ",", ",,,", "a,b,c"]);
    check!(&Colon, r":", ["", "abc", ":", ":::", "a:b:c"]);
}

#[test]
fn terminal_punctuation_preserves_unicode_whitespace_and_end_z() {
    for haystack in [
        "",
        ".",
        "word!",
        "word? \t",
        "word.\u{2003}\u{3000}",
        "word!\n",
        "word!\r\n",
        "word! \n",
        "word!\nnext",
        "word.!",
        "word? \u{2003}\n",
    ] {
        assert_parity(&TerminalPunctuation, r"[.!?][\s]*$", haystack);
    }
}
