fn main() {
    #[cfg(any(feature = "reduced", feature = "bounded-cps"))]
    let input = regexity_official_bounded::check_parity();
    #[cfg(any(feature = "backend", feature = "alternation"))]
    let input = regexity_official_bounded::warm();
    println!("{}", regexity_official_bounded::run(input));
}
