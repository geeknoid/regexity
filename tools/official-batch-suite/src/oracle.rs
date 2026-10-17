fn main() {
    if std::env::args().nth(1).as_deref() == Some("--oracle-source") {
        print!("{}", regexity_official_batch_suite::oracle_source());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--native-source") {
        print!("{}", regexity_official_batch_suite::native_source());
        return;
    }
    println!(
        "OFFICIAL_BATCH_ORACLE {}",
        serde_json::to_string(&regexity_official_batch_suite::oracle()).expect("oracle JSON")
    );
}
