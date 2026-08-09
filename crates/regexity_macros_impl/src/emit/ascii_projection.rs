use super::{class_ascii_membership_exact, class_ascii_membership_reliable};
use crate::ast::{Node, SingleUnit};
use crate::char_class::CharClass;

fn reliable_positive_tree(class: &CharClass) -> bool {
    let positive = class.negated.then(|| {
        let mut positive = class.clone();
        positive.negated = false;
        positive
    });
    class_ascii_membership_reliable(positive.as_ref().unwrap_or(class))
        && class.ops.iter().all(|(_, rhs)| reliable_positive_tree(rhs))
}

fn ascii_class(class: &CharClass) -> Option<CharClass> {
    if !class_ascii_membership_exact(class) || !reliable_positive_tree(class) {
        return None;
    }
    let mut projected = CharClass::empty();
    let mut start = None;
    for byte in 0u8..=127 {
        if class.contains(char::from(byte)) {
            start.get_or_insert(byte);
        } else if let Some(lo) = start.take() {
            projected.push_range(char::from(lo), char::from(byte - 1));
        }
    }
    if let Some(lo) = start {
        projected.push_range(char::from(lo), '\x7f');
    }
    Some(projected)
}

fn ascii_unit(unit: &SingleUnit) -> Option<SingleUnit> {
    Some(match unit {
        SingleUnit::One(ch) if ch.is_ascii() => SingleUnit::One(*ch),
        SingleUnit::One(_) => SingleUnit::Set(CharClass::empty()),
        SingleUnit::Notone(ch) => {
            let mut class = CharClass::single(*ch);
            class.negated = true;
            SingleUnit::Set(ascii_class(&class)?)
        }
        SingleUnit::Set(class) => SingleUnit::Set(ascii_class(class)?),
    })
}

/// Restrict the language to ASCII subjects, preserving contextual assertions.
pub(crate) fn ascii_projection(node: &Node) -> Option<Node> {
    Some(match node {
        Node::Empty | Node::Nothing | Node::Anchor(_) | Node::Boundary(_) => node.clone(),
        Node::One(ch) => {
            if ch.is_ascii() {
                node.clone()
            } else {
                Node::Nothing
            }
        }
        Node::Notone(ch) => {
            let SingleUnit::Set(class) = ascii_unit(&SingleUnit::Notone(*ch))? else {
                unreachable!()
            };
            Node::Set(class)
        }
        Node::Set(class) => Node::Set(ascii_class(class)?),
        Node::Multi(text) => {
            if text.is_ascii() {
                node.clone()
            } else {
                Node::Nothing
            }
        }
        Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        } => Node::SingleLoop {
            unit: ascii_unit(unit)?,
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(ascii_projection(child)?),
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Capture { child, .. } => ascii_projection(child)?,
        Node::Concatenate(children) => Node::Concatenate(
            children
                .iter()
                .map(ascii_projection)
                .collect::<Option<_>>()?,
        ),
        Node::Alternate(children) => Node::Alternate(
            children
                .iter()
                .map(ascii_projection)
                .collect::<Option<_>>()?,
        ),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::regex_options::RegexOptions;

    #[test]
    fn projected_classes_keep_exact_ascii_membership_and_exclude_high_scalars() {
        for pattern in [r"\d", r"\w", r"[^\d]", r"[a-zA-Z0-9]", r"[\p{L}\d]"] {
            let root = crate::parser::parse(pattern, RegexOptions::NONE)
                .unwrap()
                .root;
            let Node::Set(original) = root else {
                panic!("class fixture")
            };
            let Node::Set(projected) = ascii_projection(&Node::Set(original.clone())).unwrap()
            else {
                panic!("projected class fixture")
            };
            for byte in 0u8..=127 {
                assert_eq!(
                    original.contains(char::from(byte)),
                    projected.contains(char::from(byte)),
                    "{pattern} {byte}"
                );
            }
            for ch in ['é', '١', '𝟙', '世'] {
                assert!(!projected.contains(ch), "{pattern} {ch}");
            }
        }
    }
}
