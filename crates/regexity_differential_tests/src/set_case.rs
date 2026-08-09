/// One pooled `RegexSet` and its two front-ends.
pub struct SetCase {
    pub patterns: &'static [&'static str],
    pub builder: fn(&str) -> (bool, Vec<usize>),
    pub mac: fn(&str) -> (bool, Vec<usize>),
}
