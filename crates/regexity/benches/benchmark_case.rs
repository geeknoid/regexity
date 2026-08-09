use std::sync::OnceLock;

pub(super) fn name(label: &str) -> String {
    let mut name = String::new();
    for character in label.chars() {
        if character.is_ascii_alphanumeric() {
            name.push(character.to_ascii_lowercase());
        } else if !name.is_empty() && !name.ends_with('_') {
            name.push('_');
        }
    }
    let name = name.trim_end_matches('_');
    if name.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        format!("corpus_{name}")
    } else {
        name.to_owned()
    }
}

pub(super) fn prepared<T: Send + Sync + 'static>(
    slots: &'static OnceLock<Vec<OnceLock<T>>>,
    index: usize,
    count: usize,
    prepare: impl FnOnce() -> T,
) -> &'static T {
    slots.get_or_init(|| (0..count).map(|_| OnceLock::new()).collect())[index].get_or_init(prepare)
}
