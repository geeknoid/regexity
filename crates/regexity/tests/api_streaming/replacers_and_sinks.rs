//! Public streaming contracts.

use regexity::{Captures, Push, Pushable, Replacer, Sink, from_fn, regex};

regex!(WordPush, r"[a-z]{1,16}", push);

regex!(Digits, r"[0-9]{1,9}", push);

/// A replacer that is not a template, so `as_template` returns `None` and the
/// dynamic path runs.
struct Upper;

impl Replacer<str> for Upper {
    fn replace_append<S: Sink<str> + ?Sized>(&mut self, caps: &Captures<'_, str>, dst: &mut S) {
        dst.write(&caps.overall().as_str().to_uppercase());
    }
}

/// The same dynamic arm inside the streaming pusher, which has its own copy of
/// the template/replacer branch.
#[test]
fn the_pusher_also_has_a_dynamic_replacer_path() {
    // Long enough that matches complete and flush *during* the push, rather
    // than all at `finish`: the two calls have separate template/replacer
    // branches and only a mid-stream match exercises the first one.
    let hay = "one two three four five six seven eight nine ten eleven twelve";
    let mut out = String::new();
    let mut p = WordPush::pusher();
    p.push_replace(hay, &mut Upper, &mut out);
    p.finish_replace(&mut Upper, &mut out);
    assert_eq!(out, hay.to_uppercase());

    let mut templated = String::new();
    let mut p = WordPush::pusher();
    p.push_replace(hay, &mut "[$0]", &mut templated);
    p.finish_replace(&mut "[$0]", &mut templated);
    assert_eq!(
        templated,
        hay.split(' ')
            .map(|w| format!("[{w}]"))
            .collect::<Vec<_>>()
            .join(" "),
        "the template arm must still agree with the dynamic one"
    );
}

/// `Sink` for `&mut S`, which exists so one buffer can receive several pushes,
/// and the `Fields` accessors.
#[test]
fn a_borrowed_sink_forwards_to_the_one_it_borrows() {
    let mut fields = regexity::Fields::<str>::new();
    // The `&mut` impl is what makes this compile: the pusher takes the sink by
    // `&mut`, so passing `&mut &mut Fields` goes through the forwarding impl.
    let mut borrowed = &mut fields;
    let mut p = Digits::pusher();
    p.push_split("a1b22c", &mut borrowed);
    p.finish_split(&mut borrowed);
    assert_eq!(fields.as_slice(), ["a", "b", "c"]);
    assert_eq!(fields.into_vec(), ["a", "b", "c"]);
}

/// `from_fn`, and the `Sink` impl it wraps.
#[test]
fn a_function_sink_receives_every_chunk() {
    let mut written = String::new();
    let mut out = from_fn(|chunk: &str| written.push_str(chunk));
    let mut p = WordPush::pusher();
    p.push_replace("a1b", &mut "#", &mut out);
    p.finish_replace(&mut "#", &mut out);
    // `out` is not used again, so the borrow of `written` ends here.
    assert_eq!(written, "#1#");
}
