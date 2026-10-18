fn main() {
    let input = regexity_official_operation_suite::setup_native();
    let result = regexity_official_operation_suite::run(input);
    println!("OPERATION_SMOKE {result}");
}
