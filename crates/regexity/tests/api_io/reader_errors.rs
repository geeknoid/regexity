//! Public io contracts.

use std::io::{self, ErrorKind, Read};

use regexity::{Pushable, regex};

regex!(WordPush, r"[a-z]{1,16}", push);

/// A reader that fails after its first block, so the `Err` arm of the block
/// loop runs. `Interrupted` is retried rather than reported, which is the
/// distinction the arm exists to make and which no test made.
struct Flaky {
    reads: usize,
}

impl Read for Flaky {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        match self.reads {
            1 => {
                buf[..4].copy_from_slice(b"abc ");
                Ok(4)
            }
            2 => Err(io::Error::new(ErrorKind::Interrupted, "retry me")),
            _ => Err(io::Error::new(ErrorKind::BrokenPipe, "the pipe is gone")),
        }
    }
}

#[test]
fn a_failing_reader_is_reported_and_an_interrupt_is_retried() {
    let mut src = Flaky { reads: 0 };
    let mut matcher = WordPush::pusher();
    let err = regexity::io::replace_all(&mut matcher, &mut src, Vec::new(), "#")
        .expect_err("a broken pipe must surface");
    assert_eq!(err.kind(), ErrorKind::BrokenPipe);
    assert!(
        src.reads >= 3,
        "the `Interrupted` read must have been retried rather than reported, \
         so the loop reached the third read: {} reads",
        src.reads
    );
}
