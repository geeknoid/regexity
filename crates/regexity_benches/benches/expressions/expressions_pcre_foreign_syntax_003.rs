//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_003";
regexity::regex!(
    Native0,
    "\\<figure\\s+[^\\>]+\\>[^<]*\\<\\/figure\\>",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\<figure\\s+[^\\>]+\\>[^\\<]*\\<\\/figure\\>",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "\\A#?(?:\\h{6}|\\h{3})\\z", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\\A(?:\\h{2}:)*\\h{2}\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "\\A(?:^~)?(?<slug>[\\w-]{1,110})\\Z",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\A(?:spotify):(?:user):(?<type>[a-zA-Z0-9]+):(?:playlist):(?<id>\\w{22})\\Z",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\\A(?:spotify):(?<type>track|artist|playlist|album|episode|show):(?<id>\\w{22})\\Z",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\A(?<id>[\\w-]{1,60})\\Z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\A(?<id>\\d{1,20})\\Z", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\A(?<id>\\d{10,20})\\Z", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\A(?<id>\\w{,32})\\Z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\A(?<id>\\w{12,14})\\Z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\A(?<post_id>[\\w-]{11})\\Z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\A(?<clip_slug>[a-zA-Z0-9-]{,100})\\Z",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\A(?<video_id>\\d+)\\Z", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\A(?<video_id>\\d{1,9})\\Z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\A(?<comment_id>\\w+)\\Z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "\\A(\\\\A|\\^)|(\\\\Z|\\\\z|\\$)\\Z",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "\\A(at://)?did:plc:[a-z0-9]+/app\\.bsky\\.feed\\.post/[a-z0-9]+\\Z",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "\\A(view=(preview|editor|both))|(file=(.*))|(embed=1)|(hideExplorer=1)|(hideNavigation=1)|(theme=(default|light|dark))|(ctl=1)|(devtoolsheight=\\d)|(hidedevtools=1)|(initialpath=(.*))|(showSidebar=1)|(terminalHeight=\\d)|(startScript=(.*))\\Z",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "\\A(owner=[\\w-]+)|(repo=[\\w-]+)|(file=.*)|(ref=.*)\\Z",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "\\A(theme=darcula)|(readOnly=true)|(from=\\d)|(to=\\d)\\Z",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "\\A(https|http)://jsitor\\.com/embed/[\\w\\-?&]+\\Z",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "\\A[ -.0-~]+\\Z", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native25, "\\A[\\w\\-?&]+\\Z", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\A\\d+(\\.\\d+)*\\Z", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\A\\d+(\\.\\d+)+\\Z", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\A\\s*/\\*\\+?\\s?|\\s?\\*/\\s*\\Z",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\\A`([^`]*)`\\Z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\AHEAD(?:-(?<commit>.*))?\\Z", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "\\Aat://(?<did>did:plc:[a-z0-9]+)/app\\.bsky\\.feed\\.post/(?<post_id>[a-z0-9]+)\\Z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6923usize,
        id: "b479039d61629ad3",
        pattern: "\\<figure\\s+[^\\>]+\\>[^<]*\\<\\/figure\\>",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\<figure\\s+[^\\>]+\\>[^<]*\\<\\/figure\\>\n                 ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 6924usize,
        id: "a6b524bf5075b82d",
        pattern: "\\<figure\\s+[^\\>]+\\>[^\\<]*\\<\\/figure\\>",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/media/helpers/MediaView.php",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\<figure\\s+[^\\>]+\\>[^\\<]*\\<\\/figure\\>\n                 ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 6967usize,
        id: "8cef1910b5efdfff",
        pattern: "\\A#?(?:\\h{6}|\\h{3})\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/users/setting.rb",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A#?(?:\\h{6}|\\h{3})\\z\n           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 6999usize,
        id: "ea80df67992a58b0",
        pattern: "\\A(?:\\h{2}:)*\\h{2}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?:\\h{2}:)*\\h{2}\\z\n         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7000usize,
        id: "468ddf211ab29013",
        pattern: "\\A(?:^~)?(?<slug>[\\w-]{1,110})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/glitch_tag.rb",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?:^~)?(?<slug>[\\w-]{1,110})\\Z\n                                  ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7003usize,
        id: "3b697d3776771456",
        pattern: "\\A(?:spotify):(?:user):(?<type>[a-zA-Z0-9]+):(?:playlist):(?<id>\\w{22})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/spotify_tag.rb",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?:spotify):(?:user):(?<type>[a-zA-Z0-9]+):(?:playlist):(?<id>\\w{22})\\Z\n                                                                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7004usize,
        id: "b16ff1b2339784f7",
        pattern: "\\A(?:spotify):(?<type>track|artist|playlist|album|episode|show):(?<id>\\w{22})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/spotify_tag.rb",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?:spotify):(?<type>track|artist|playlist|album|episode|show):(?<id>\\w{22})\\Z\n                                                                                 ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7011usize,
        id: "a6a6fb49ead252a6",
        pattern: "\\A(?<id>[\\w-]{1,60})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackblitz_tag.rb",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<id>[\\w-]{1,60})\\Z\n                        ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7012usize,
        id: "5f4fbd907d888bc0",
        pattern: "\\A(?<id>\\d{1,20})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackexchange_tag.rb",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<id>\\d{1,20})\\Z\n                     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7013usize,
        id: "e435920a6787b404",
        pattern: "\\A(?<id>\\d{10,20})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/tweet_tag.rb",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<id>\\d{10,20})\\Z\n                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7014usize,
        id: "6766de15a0a0de7d",
        pattern: "\\A(?<id>\\w{,32})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/speakerdeck_tag.rb",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<id>\\w{,32})\\Z\n               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7015usize,
        id: "2e254258e23ee6b0",
        pattern: "\\A(?<id>\\w{12,14})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/slideshare_tag.rb",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<id>\\w{12,14})\\Z\n                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7017usize,
        id: "a18e7f4d975cc3ac",
        pattern: "\\A(?<post_id>[\\w-]{11})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/instagram_tag.rb",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<post_id>[\\w-]{11})\\Z\n                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 7008usize,
        id: "e0c7c17db915ec22",
        pattern: "\\A(?<clip_slug>[a-zA-Z0-9-]{,100})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/twitch_tag.rb",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<clip_slug>[a-zA-Z0-9-]{,100})\\Z\n                                ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 7021usize,
        id: "5f5a10861082a3b4",
        pattern: "\\A(?<video_id>\\d+)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/twitch_tag.rb",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<video_id>\\d+)\\Z\n                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 7022usize,
        id: "98deb16a50a10ae5",
        pattern: "\\A(?<video_id>\\d{1,9})\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/blogcast_tag.rb",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<video_id>\\d{1,9})\\Z\n                          ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 7009usize,
        id: "ac4ac04c662832df",
        pattern: "\\A(?<comment_id>\\w+)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/comment_tag.rb",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(?<comment_id>\\w+)\\Z\n                        ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 7039usize,
        id: "050b5fdb22f0475d",
        pattern: "\\A(\\\\A|\\^)|(\\\\Z|\\\\z|\\$)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/mapper.rb",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(\\\\A|\\^)|(\\\\Z|\\\\z|\\$)\\Z\n                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 7046usize,
        id: "fdef7e11b7e3987d",
        pattern: "\\A(at://)?did:plc:[a-z0-9]+/app\\.bsky\\.feed\\.post/[a-z0-9]+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bluesky_tag.rb",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(at://)?did:plc:[a-z0-9]+/app\\.bsky\\.feed\\.post/[a-z0-9]+\\Z\n                                                               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 7057usize,
        id: "d9e3c493908936a2",
        pattern: "\\A(view=(preview|editor|both))|(file=(.*))|(embed=1)|(hideExplorer=1)|(hideNavigation=1)|(theme=(default|light|dark))|(ctl=1)|(devtoolsheight=\\d)|(hidedevtools=1)|(initialpath=(.*))|(showSidebar=1)|(terminalHeight=\\d)|(startScript=(.*))\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackblitz_tag.rb",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(view=(preview|editor|both))|(file=(.*))|(embed=1)|(hideExplorer=1)|(hideNavigation=1)|(theme=(default|light|dark))|(ctl=1)|(devtoolsheight=\\d)|(hidedevtools=1)|(initialpath=(.*))|(showSidebar=1)|(terminalHeight=\\d)|(startScript=(.*))\\Z\n                                                                                                                                                                                                                                                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 7054usize,
        id: "266be4fa610cf946",
        pattern: "\\A(owner=[\\w-]+)|(repo=[\\w-]+)|(file=.*)|(ref=.*)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackery_tag.rb",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(owner=[\\w-]+)|(repo=[\\w-]+)|(file=.*)|(ref=.*)\\Z\n                                                     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 7055usize,
        id: "09b51e820a8c28ce",
        pattern: "\\A(theme=darcula)|(readOnly=true)|(from=\\d)|(to=\\d)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/kotlin_tag.rb",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(theme=darcula)|(readOnly=true)|(from=\\d)|(to=\\d)\\Z\n                                                       ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 7051usize,
        id: "8b12397d8cbdae73",
        pattern: "\\A(https|http)://jsitor\\.com/embed/[\\w\\-?&]+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/jsitor_tag.rb",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A(https|http)://jsitor\\.com/embed/[\\w\\-?&]+\\Z\n                                                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 7092usize,
        id: "f64f8fda03d2f2ef",
        pattern: "\\A[ -.0-~]+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/ssl/base.rb",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A[ -.0-~]+\\Z\n               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 7121usize,
        id: "32d6c9fe110c6135",
        pattern: "\\A[\\p{Alnum}\\u{00A9}-\\u{1f9ff}_][\\p{Alnum}\\p{Pd}\\u{002B}\\u{00A9}-\\u{1f9ff}_\\. ]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 14: malformed hex escape"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A[\\p{Alnum}\\u{00A9}-\\u{1f9ff}_][\\p{Alnum}\\p{Pd}\\u{002B}\\u{00A9}-\\u{1f9ff}_\\. ]*\\z\n       ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 7124usize,
        id: "3a56d2b8ccc5fa46",
        pattern: "\\A[\\w\\-?&]+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/jsitor_tag.rb",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A[\\w\\-?&]+\\Z\n               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 7183usize,
        id: "a844467969f82d19",
        pattern: "\\A\\d+(\\.\\d+)*\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle_version.rb",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A\\d+(\\.\\d+)*\\Z\n                 ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 7184usize,
        id: "9e551b7963fbf3be",
        pattern: "\\A\\d+(\\.\\d+)+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle_version.rb",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A\\d+(\\.\\d+)+\\Z\n                 ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 7195usize,
        id: "3b2e631d46bd4462",
        pattern: "\\A\\s*/\\*\\+?\\s?|\\s?\\*/\\s*\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract/quoting.rb",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A\\s*/\\*\\+?\\s?|\\s?\\*/\\s*\\Z\n                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 7201usize,
        id: "ff3cc1ac6e4a565d",
        pattern: "\\A`([^`]*)`\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/yard/docstring_parser.rb",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A`([^`]*)`\\Z\n               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 7079usize,
        id: "9f205251fa6d77d9",
        pattern: "\\AHEAD(?:-(?<commit>.*))?\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
        dialect: "pcre",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\AHEAD(?:-(?<commit>.*))?\\Z\n                             ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7205usize,
        id: "48ecc27bb8273b18",
        pattern: "\\Aat://(?<did>did:plc:[a-z0-9]+)/app\\.bsky\\.feed\\.post/(?<post_id>[a-z0-9]+)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bluesky_tag.rb",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\Aat://(?<did>did:plc:[a-z0-9]+)/app\\.bsky\\.feed\\.post/(?<post_id>[a-z0-9]+)\\Z\n                                                                                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_b479039d61629ad3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B479039D61629AD3,
        GROUP_NAME,
        "count_pcre_figure_s_figure_b479039d61629ad3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b479039d61629ad3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b479039d61629ad3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b479039d61629ad3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b479039d61629ad3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b479039d61629ad3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b479039d61629ad3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b479039d61629ad3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b479039d61629ad3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b479039d61629ad3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b479039d61629ad3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b479039d61629ad3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b479039d61629ad3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b479039d61629ad3)]
    fn native_b479039d61629ad3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b479039d61629ad3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6b524bf5075b82d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6B524BF5075B82D,
        GROUP_NAME,
        "count_pcre_figure_s_figure_a6b524bf5075b82d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6b524bf5075b82d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6b524bf5075b82d)]
    fn native_a6b524bf5075b82d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6b524bf5075b82d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cef1910b5efdfff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CEF1910B5EFDFFF,
        GROUP_NAME,
        "count_pcre_a_h_6_h_8cef1910b5efdfff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cef1910b5efdfff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cef1910b5efdfff)]
    fn native_8cef1910b5efdfff(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cef1910b5efdfff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea80df67992a58b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA80DF67992A58B0,
        GROUP_NAME,
        "count_pcre_a_h_2_h_ea80df67992a58b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea80df67992a58b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea80df67992a58b0)]
    fn native_ea80df67992a58b0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea80df67992a58b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_468ddf211ab29013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_468DDF211AB29013,
        GROUP_NAME,
        "count_pcre_a_slug_w_1_468ddf211ab29013"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_468ddf211ab29013)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_468ddf211ab29013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_468ddf211ab29013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_468ddf211ab29013)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_468ddf211ab29013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_468ddf211ab29013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_468ddf211ab29013)]
    #[bench::zero_run(args = (7usize), setup = setup_native_468ddf211ab29013)]
    #[bench::space_run(args = (8usize), setup = setup_native_468ddf211ab29013)]
    #[bench::newline_run(args = (9usize), setup = setup_native_468ddf211ab29013)]
    #[bench::alternating(args = (10usize), setup = setup_native_468ddf211ab29013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_468ddf211ab29013)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_468ddf211ab29013)]
    fn native_468ddf211ab29013(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_468ddf211ab29013"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b697d3776771456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B697D3776771456,
        GROUP_NAME,
        "count_pcre_a_spotify_user_type_3b697d3776771456"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b697d3776771456)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b697d3776771456)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b697d3776771456)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b697d3776771456)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b697d3776771456)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b697d3776771456)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b697d3776771456)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b697d3776771456)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b697d3776771456)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b697d3776771456)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b697d3776771456)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b697d3776771456)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b697d3776771456)]
    fn native_3b697d3776771456(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b697d3776771456"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b16ff1b2339784f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B16FF1B2339784F7,
        GROUP_NAME,
        "count_pcre_a_spotify_type_track_b16ff1b2339784f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b16ff1b2339784f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b16ff1b2339784f7)]
    fn native_b16ff1b2339784f7(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b16ff1b2339784f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6a6fb49ead252a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6A6FB49EAD252A6,
        GROUP_NAME,
        "count_pcre_a_id_w_1_a6a6fb49ead252a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6a6fb49ead252a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6a6fb49ead252a6)]
    fn native_a6a6fb49ead252a6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6a6fb49ead252a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f4fbd907d888bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F4FBD907D888BC0,
        GROUP_NAME,
        "count_pcre_a_id_d_1_5f4fbd907d888bc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f4fbd907d888bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f4fbd907d888bc0)]
    fn native_5f4fbd907d888bc0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f4fbd907d888bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e435920a6787b404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E435920A6787B404,
        GROUP_NAME,
        "count_pcre_a_id_d_10_e435920a6787b404"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e435920a6787b404)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e435920a6787b404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e435920a6787b404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e435920a6787b404)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e435920a6787b404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e435920a6787b404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e435920a6787b404)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e435920a6787b404)]
    #[bench::space_run(args = (8usize), setup = setup_native_e435920a6787b404)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e435920a6787b404)]
    #[bench::alternating(args = (10usize), setup = setup_native_e435920a6787b404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e435920a6787b404)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e435920a6787b404)]
    fn native_e435920a6787b404(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e435920a6787b404"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6766de15a0a0de7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6766DE15A0A0DE7D,
        GROUP_NAME,
        "count_pcre_a_id_w_32_6766de15a0a0de7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6766de15a0a0de7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6766de15a0a0de7d)]
    fn native_6766de15a0a0de7d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6766de15a0a0de7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e254258e23ee6b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E254258E23EE6B0,
        GROUP_NAME,
        "count_pcre_a_id_w_12_2e254258e23ee6b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e254258e23ee6b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e254258e23ee6b0)]
    fn native_2e254258e23ee6b0(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e254258e23ee6b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a18e7f4d975cc3ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A18E7F4D975CC3AC,
        GROUP_NAME,
        "count_pcre_a_post_id_w_a18e7f4d975cc3ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a18e7f4d975cc3ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a18e7f4d975cc3ac)]
    fn native_a18e7f4d975cc3ac(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a18e7f4d975cc3ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0c7c17db915ec22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0C7C17DB915EC22,
        GROUP_NAME,
        "count_pcre_a_clip_slug_a_e0c7c17db915ec22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0c7c17db915ec22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0c7c17db915ec22)]
    fn native_e0c7c17db915ec22(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0c7c17db915ec22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f5a10861082a3b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F5A10861082A3B4,
        GROUP_NAME,
        "count_pcre_a_video_id_d_5f5a10861082a3b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f5a10861082a3b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f5a10861082a3b4)]
    fn native_5f5a10861082a3b4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f5a10861082a3b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98deb16a50a10ae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98DEB16A50A10AE5,
        GROUP_NAME,
        "count_pcre_a_video_id_d_98deb16a50a10ae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::space_run(args = (8usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::alternating(args = (10usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98deb16a50a10ae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98deb16a50a10ae5)]
    fn native_98deb16a50a10ae5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98deb16a50a10ae5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac4ac04c662832df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC4AC04C662832DF,
        GROUP_NAME,
        "count_pcre_a_comment_id_w_ac4ac04c662832df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac4ac04c662832df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac4ac04c662832df)]
    fn native_ac4ac04c662832df(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac4ac04c662832df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_050b5fdb22f0475d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_050B5FDB22F0475D,
        GROUP_NAME,
        "count_pcre_a_a_z_z_050b5fdb22f0475d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::space_run(args = (8usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::alternating(args = (10usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_050b5fdb22f0475d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_050b5fdb22f0475d)]
    fn native_050b5fdb22f0475d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_050b5fdb22f0475d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdef7e11b7e3987d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDEF7E11B7E3987D,
        GROUP_NAME,
        "count_pcre_a_at_did_plc_fdef7e11b7e3987d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdef7e11b7e3987d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdef7e11b7e3987d)]
    fn native_fdef7e11b7e3987d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdef7e11b7e3987d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9e3c493908936a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9E3C493908936A2,
        GROUP_NAME,
        "count_pcre_a_view_preview_editor_d9e3c493908936a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9e3c493908936a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9e3c493908936a2)]
    fn native_d9e3c493908936a2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9e3c493908936a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_266be4fa610cf946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_266BE4FA610CF946,
        GROUP_NAME,
        "count_pcre_a_owner_w_repo_266be4fa610cf946"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_266be4fa610cf946)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_266be4fa610cf946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_266be4fa610cf946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_266be4fa610cf946)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_266be4fa610cf946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_266be4fa610cf946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_266be4fa610cf946)]
    #[bench::zero_run(args = (7usize), setup = setup_native_266be4fa610cf946)]
    #[bench::space_run(args = (8usize), setup = setup_native_266be4fa610cf946)]
    #[bench::newline_run(args = (9usize), setup = setup_native_266be4fa610cf946)]
    #[bench::alternating(args = (10usize), setup = setup_native_266be4fa610cf946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_266be4fa610cf946)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_266be4fa610cf946)]
    fn native_266be4fa610cf946(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_266be4fa610cf946"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09b51e820a8c28ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09B51E820A8C28CE,
        GROUP_NAME,
        "count_pcre_a_theme_darcula_readonly_09b51e820a8c28ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09b51e820a8c28ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09b51e820a8c28ce)]
    fn native_09b51e820a8c28ce(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09b51e820a8c28ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b12397d8cbdae73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B12397D8CBDAE73,
        GROUP_NAME,
        "count_pcre_a_https_http_jsitor_8b12397d8cbdae73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b12397d8cbdae73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b12397d8cbdae73)]
    fn native_8b12397d8cbdae73(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b12397d8cbdae73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f64f8fda03d2f2ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F64F8FDA03D2F2EF,
        GROUP_NAME,
        "count_pcre_a_0_z_f64f8fda03d2f2ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f64f8fda03d2f2ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f64f8fda03d2f2ef)]
    fn native_f64f8fda03d2f2ef(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f64f8fda03d2f2ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a56d2b8ccc5fa46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A56D2B8CCC5FA46,
        GROUP_NAME,
        "count_pcre_a_w_z_3a56d2b8ccc5fa46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a56d2b8ccc5fa46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a56d2b8ccc5fa46)]
    fn native_3a56d2b8ccc5fa46(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a56d2b8ccc5fa46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a844467969f82d19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A844467969F82D19,
        GROUP_NAME,
        "count_pcre_a_d_d_z_a844467969f82d19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a844467969f82d19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a844467969f82d19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a844467969f82d19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a844467969f82d19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a844467969f82d19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a844467969f82d19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a844467969f82d19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a844467969f82d19)]
    #[bench::space_run(args = (8usize), setup = setup_native_a844467969f82d19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a844467969f82d19)]
    #[bench::alternating(args = (10usize), setup = setup_native_a844467969f82d19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a844467969f82d19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a844467969f82d19)]
    fn native_a844467969f82d19(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a844467969f82d19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e551b7963fbf3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E551B7963FBF3BE,
        GROUP_NAME,
        "count_pcre_a_d_d_z_9e551b7963fbf3be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e551b7963fbf3be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e551b7963fbf3be)]
    fn native_9e551b7963fbf3be(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e551b7963fbf3be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b2e631d46bd4462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B2E631D46BD4462,
        GROUP_NAME,
        "count_pcre_a_s_s_s_3b2e631d46bd4462"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b2e631d46bd4462)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b2e631d46bd4462)]
    fn native_3b2e631d46bd4462(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b2e631d46bd4462"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff3cc1ac6e4a565d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FF3CC1AC6E4A565D, GROUP_NAME, "count_pcre_a_z_ff3cc1ac6e4a565d")]
    #[bench::empty(args = (0usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff3cc1ac6e4a565d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff3cc1ac6e4a565d)]
    fn native_ff3cc1ac6e4a565d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff3cc1ac6e4a565d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f205251fa6d77d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F205251FA6D77D9,
        GROUP_NAME,
        "count_pcre_ahead_commit_z_9f205251fa6d77d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f205251fa6d77d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f205251fa6d77d9)]
    fn native_9f205251fa6d77d9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f205251fa6d77d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48ecc27bb8273b18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48ECC27BB8273B18,
        GROUP_NAME,
        "count_pcre_aat_did_did_plc_48ecc27bb8273b18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::space_run(args = (8usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::alternating(args = (10usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48ecc27bb8273b18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48ecc27bb8273b18)]
    fn native_48ecc27bb8273b18(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48ecc27bb8273b18"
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
                criterion::BenchmarkId::new(NATIVE_B479039D61629AD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b479039d61629ad3(regime);
                    bencher.iter(|| native_b479039d61629ad3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6B524BF5075B82D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6b524bf5075b82d(regime);
                    bencher.iter(|| native_a6b524bf5075b82d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CEF1910B5EFDFFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cef1910b5efdfff(regime);
                    bencher.iter(|| native_8cef1910b5efdfff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA80DF67992A58B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea80df67992a58b0(regime);
                    bencher.iter(|| native_ea80df67992a58b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_468DDF211AB29013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_468ddf211ab29013(regime);
                    bencher.iter(|| native_468ddf211ab29013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B697D3776771456.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b697d3776771456(regime);
                    bencher.iter(|| native_3b697d3776771456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B16FF1B2339784F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b16ff1b2339784f7(regime);
                    bencher.iter(|| native_b16ff1b2339784f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6A6FB49EAD252A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6a6fb49ead252a6(regime);
                    bencher.iter(|| native_a6a6fb49ead252a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F4FBD907D888BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f4fbd907d888bc0(regime);
                    bencher.iter(|| native_5f4fbd907d888bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E435920A6787B404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e435920a6787b404(regime);
                    bencher.iter(|| native_e435920a6787b404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6766DE15A0A0DE7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6766de15a0a0de7d(regime);
                    bencher.iter(|| native_6766de15a0a0de7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E254258E23EE6B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e254258e23ee6b0(regime);
                    bencher.iter(|| native_2e254258e23ee6b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A18E7F4D975CC3AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a18e7f4d975cc3ac(regime);
                    bencher.iter(|| native_a18e7f4d975cc3ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0C7C17DB915EC22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0c7c17db915ec22(regime);
                    bencher.iter(|| native_e0c7c17db915ec22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F5A10861082A3B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f5a10861082a3b4(regime);
                    bencher.iter(|| native_5f5a10861082a3b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98DEB16A50A10AE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98deb16a50a10ae5(regime);
                    bencher.iter(|| native_98deb16a50a10ae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC4AC04C662832DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac4ac04c662832df(regime);
                    bencher.iter(|| native_ac4ac04c662832df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_050B5FDB22F0475D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_050b5fdb22f0475d(regime);
                    bencher.iter(|| native_050b5fdb22f0475d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDEF7E11B7E3987D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdef7e11b7e3987d(regime);
                    bencher.iter(|| native_fdef7e11b7e3987d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9E3C493908936A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9e3c493908936a2(regime);
                    bencher.iter(|| native_d9e3c493908936a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_266BE4FA610CF946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_266be4fa610cf946(regime);
                    bencher.iter(|| native_266be4fa610cf946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09B51E820A8C28CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09b51e820a8c28ce(regime);
                    bencher.iter(|| native_09b51e820a8c28ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B12397D8CBDAE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b12397d8cbdae73(regime);
                    bencher.iter(|| native_8b12397d8cbdae73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F64F8FDA03D2F2EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f64f8fda03d2f2ef(regime);
                    bencher.iter(|| native_f64f8fda03d2f2ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A56D2B8CCC5FA46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a56d2b8ccc5fa46(regime);
                    bencher.iter(|| native_3a56d2b8ccc5fa46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A844467969F82D19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a844467969f82d19(regime);
                    bencher.iter(|| native_a844467969f82d19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E551B7963FBF3BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e551b7963fbf3be(regime);
                    bencher.iter(|| native_9e551b7963fbf3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B2E631D46BD4462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b2e631d46bd4462(regime);
                    bencher.iter(|| native_3b2e631d46bd4462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF3CC1AC6E4A565D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff3cc1ac6e4a565d(regime);
                    bencher.iter(|| native_ff3cc1ac6e4a565d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F205251FA6D77D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f205251fa6d77d9(regime);
                    bencher.iter(|| native_9f205251fa6d77d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48ECC27BB8273B18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48ecc27bb8273b18(regime);
                    bencher.iter(|| native_48ecc27bb8273b18(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B479039D61629AD3 , NATIVE_A6B524BF5075B82D , NATIVE_8CEF1910B5EFDFFF , NATIVE_EA80DF67992A58B0 , NATIVE_468DDF211AB29013 , NATIVE_3B697D3776771456 , NATIVE_B16FF1B2339784F7 , NATIVE_A6A6FB49EAD252A6 , NATIVE_5F4FBD907D888BC0 , NATIVE_E435920A6787B404 , NATIVE_6766DE15A0A0DE7D , NATIVE_2E254258E23EE6B0 , NATIVE_A18E7F4D975CC3AC , NATIVE_E0C7C17DB915EC22 , NATIVE_5F5A10861082A3B4 , NATIVE_98DEB16A50A10AE5 , NATIVE_AC4AC04C662832DF , NATIVE_050B5FDB22F0475D , NATIVE_FDEF7E11B7E3987D , NATIVE_D9E3C493908936A2 , NATIVE_266BE4FA610CF946 , NATIVE_09B51E820A8C28CE , NATIVE_8B12397D8CBDAE73 , NATIVE_F64F8FDA03D2F2EF , NATIVE_3A56D2B8CCC5FA46 , NATIVE_A844467969F82D19 , NATIVE_9E551B7963FBF3BE , NATIVE_3B2E631D46BD4462 , NATIVE_FF3CC1AC6E4A565D , NATIVE_9F205251FA6D77D9 , NATIVE_48ECC27BB8273B18] , } , } ,);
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
