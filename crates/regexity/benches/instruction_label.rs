fn record_instruction_label(function: &str, id: &str, label: &str) {
    let Some(directory) = std::env::var_os("REGEXITY_INSTRUCTION_LABEL_DIR") else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory).expect("create instruction-label directory");
    std::fs::write(directory.join(format!("{function}--{id}")), label)
        .expect("write instruction label");
}
