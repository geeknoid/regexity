fn record_instruction_label(function: &str, id: &str, label: &str) {
    use std::env;
    use std::fs;
    use std::path::PathBuf;

    let Some(directory) = env::var_os("REGEXITY_INSTRUCTION_LABEL_DIR") else {
        return;
    };
    let directory = PathBuf::from(directory);
    fs::create_dir_all(&directory).expect("create instruction-label directory");
    fs::write(directory.join(format!("{function}--{id}")), label)
        .expect("write instruction label");
}
