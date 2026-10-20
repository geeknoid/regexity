// Shared by the public macro tests and the compiled reduce(false) controls.
macro_rules! operations_snapshot {
    ($matcher:expr, $text:expr) => {{
        let matcher = $matcher;
        let text = $text;
        let mut snapshot = vec![
            format!("{:?}", matcher.is_match(text)),
            format!("{:?}", matcher.find(text).map(|m| m.range())),
            format!(
                "{:?}",
                matcher
                    .find_iter(text)
                    .map(|m| m.range())
                    .collect::<Vec<_>>()
            ),
            format!(
                "{:?}",
                matcher.captures(text).map(|c| (0..c.len())
                    .map(|i| c.get(i).map(|m| m.range()))
                    .collect::<Vec<_>>())
            ),
            format!(
                "{:?}",
                matcher
                    .captures_iter(text)
                    .map(|c| (0..c.len())
                        .map(|i| c.get(i).map(|m| m.range()))
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            ),
            format!("{:?}", matcher.replace(text, "<$0:$1>")),
            format!("{:?}", matcher.replace_all(text, "<$0:$1>")),
            format!("{:?}", matcher.replacen(text, 2, "<$0:$1>")),
            format!("{:?}", matcher.split(text).collect::<Vec<_>>()),
            format!("{:?}", matcher.splitn(text, 3).collect::<Vec<_>>()),
        ];
        let mut locations = matcher.capture_locations();
        snapshot.push(format!(
            "{:?}",
            (
                matcher
                    .captures_read(&mut locations, text)
                    .map(|m| m.range()),
                (0..locations.len())
                    .map(|i| locations.get(i))
                    .collect::<Vec<_>>()
            )
        ));
        for at in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
            snapshot.push(format!(
                "{:?}",
                (
                    matcher.is_match_at(text, at),
                    matcher.find_at(text, at).map(|m| m.range()),
                    matcher.captures_at(text, at).map(|c| (0..c.len())
                        .map(|i| c.get(i).map(|m| m.range()))
                        .collect::<Vec<_>>()),
                )
            ));
            snapshot.push(format!(
                "{:?}",
                (
                    matcher
                        .captures_read_at(&mut locations, text, at)
                        .map(|m| m.range()),
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Vec<_>>()
                )
            ));
        }
        snapshot
    }};
}
