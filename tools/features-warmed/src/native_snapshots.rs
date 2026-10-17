macro_rules! snapshot {
    ($ty:ident, byte_count, $corpus:expr) => {
        crate::parity::native_bytes(&$ty, $corpus.bytes())
    };
    ($ty:ident, push_blocks, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_blocks", $corpus.text(), PUSH_BLOCK)
    };
    ($ty:ident, push_replace_4k, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_replace", $corpus.text(), 4 * 1024)
    };
    ($ty:ident, push_replace_64k, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_replace", $corpus.text(), 64 * 1024)
    };
    ($ty:ident, push_replace_256k, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_replace", $corpus.text(), 256 * 1024)
    };
    ($ty:ident, push_split_4k, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_split", $corpus.text(), 4 * 1024)
    };
    ($ty:ident, push_split_64k, $corpus:expr) => {
        crate::parity::native_stream::<$ty>("push_split", $corpus.text(), 64 * 1024)
    };
    ($ty:ident, io_replace, $corpus:expr) => {
        crate::parity::native_io::<$ty>(
            "io_replace",
            $corpus.text(),
            regexity::io::DEFAULT_BLOCK_SIZE,
        )
    };
    ($ty:ident, io_split_4k, $corpus:expr) => {
        crate::parity::native_io::<$ty>("io_split", $corpus.text(), 4 * 1024)
    };
    ($ty:ident, io_split_64k, $corpus:expr) => {
        crate::parity::native_io::<$ty>("io_split", $corpus.text(), 64 * 1024)
    };
    ($ty:ident, $work:ident, $corpus:expr) => {
        crate::parity::native_text(&$ty, stringify!($work), $corpus.text())
    };
}

fn set_snapshot(index: usize) -> serde_json::Value {
    let case = &SET_FEATURES[index - FEATURES.len()];
    if case.name.contains("poor") {
        crate::parity::native_set(&SetLiteralPoor, case.corpus.text())
    } else if case.name.contains("dense") {
        crate::parity::native_set(&SetLiteralDense, case.corpus.text())
    } else {
        crate::parity::native_set(&SetLiteralRich, case.corpus.text())
    }
}

pub(super) struct ChunkedReader<'a>(Chunked<'a>);

impl<'a> ChunkedReader<'a> {
    pub(super) fn new(bytes: &'a [u8], chunk: usize) -> Self {
        Self(Chunked {
            bytes,
            at: 0,
            chunk,
        })
    }
}

impl std::io::Read for ChunkedReader<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        std::io::Read::read(&mut self.0, out)
    }
}

include!(concat!(env!("OUT_DIR"), "/native_snapshots.rs"));
