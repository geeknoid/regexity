#[allow(dead_code)]
mod original {
    include!("../../../../crates/regexity/benches/corpus.rs");
}

use original::Corpus;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args_os()
        .nth(1)
        .ok_or("expected output directory")?;
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory)?;
    let corpora = [
        Corpus::Barren,
        Corpus::Binary,
        Corpus::Capitals,
        Corpus::Code,
        Corpus::Cyrillic,
        Corpus::DateTokens,
        Corpus::Digits,
        Corpus::Logs,
        Corpus::Lower,
        Corpus::Prose,
        Corpus::Prose1k,
        Corpus::ProseShort,
        Corpus::Redos,
        Corpus::RedosShort,
        Corpus::Reset,
        Corpus::Reset1k,
        Corpus::Stream,
        Corpus::Unicode,
        Corpus::Uuids,
        Corpus::UuidsShort,
    ];
    for corpus in corpora {
        std::fs::write(directory.join(format!("{corpus:?}.bin")), corpus.bytes())?;
    }
    Ok(())
}
