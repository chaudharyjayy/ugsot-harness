use super::{diagrams, Node};

pub(super) struct Choice {
    pub offset: usize,
    pub label: String,
    pub kind: &'static str,
    pub selected: Option<bool>,
}

/// Read one question's depth-first snapshot. A row's position matters even
/// when its label is empty or identical to another row's label.
pub(super) fn extract(nodes: &[Node]) -> Vec<Choice> {
    let mut choices = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        let kind = match node.role.as_str() {
            "AXRadioButton" => "radio",
            "AXCheckBox" => "checkbox",
            _ => continue,
        };
        if [&node.title, &node.desc, &node.value]
            .iter()
            .any(|text| is_chrome(kind, text))
        {
            continue;
        }

        let name = first_text([&node.title, &node.desc]).unwrap_or_default();
        let label = if incomplete(name) {
            let description = node.desc.trim();
            let detail = if incomplete(description) {
                child_label(node.depth, &nodes[index + 1..])
            } else {
                description.to_owned()
            };
            if is_chrome(kind, &detail) {
                continue;
            }
            if detail.is_empty() || detail == name {
                name.to_owned()
            } else if name.is_empty() || detail.split_whitespace().next() == Some(name) {
                detail
            } else {
                format!("{name} {detail}")
            }
        } else {
            name.to_owned()
        };
        let selected = match node.value.trim() {
            s if s == "1" || s.eq_ignore_ascii_case("true") => Some(true),
            s if s == "0" || s.eq_ignore_ascii_case("false") => Some(false),
            _ => None,
        };
        choices.push(Choice {
            offset: index,
            label,
            kind,
            selected,
        });
    }
    choices
}

pub(super) fn incomplete(label: &str) -> bool {
    let label = label.trim().trim_end_matches(['.', ')']);
    label.is_empty() || (label.len() == 1 && label.as_bytes()[0].is_ascii_alphabetic())
}

fn is_chrome(kind: &str, text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let matches = |name: &str| lower.split_whitespace().eq(name.split_whitespace());
    match kind {
        "radio" => matches("attempt close attempt"),
        "checkbox" => matches("mark for review") || matches("full screen"),
        _ => false,
    }
}

fn first_text<const N: usize>(fields: [&str; N]) -> Option<&str> {
    fields.into_iter().map(str::trim).find(|s| !s.is_empty())
}

fn child_label(depth: usize, tail: &[Node]) -> String {
    let mut parts = Vec::new();
    let mut skip_below = None;
    for (index, child) in tail
        .iter()
        .take_while(|child| child.depth > depth)
        .enumerate()
    {
        if skip_below.is_some_and(|level| child.depth > level) {
            continue;
        }
        skip_below = None;

        match child.role.as_str() {
            // A nested control owns its text. The outer loop still visits it.
            "AXRadioButton" | "AXCheckBox" | "AXButton" => {
                skip_below = Some(child.depth);
            }
            role if diagrams::is_diagram(role) => {
                if let Some(label) = diagrams::first(&tail[index..]) {
                    parts.push(label);
                }
                skip_below = Some(child.depth);
            }
            "AXStaticText" => {
                if let Some(text) = first_text([&child.value, &child.title, &child.desc]) {
                    parts.push(text.to_owned());
                    skip_below = Some(child.depth);
                }
            }
            _ => {}
        }
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(depth: usize, role: &str, title: &str, desc: &str, value: &str) -> Node {
        Node {
            depth,
            role: role.into(),
            title: title.into(),
            desc: desc.into(),
            value: value.into(),
            ..Node::default()
        }
    }

    #[test]
    fn keeps_duplicate_and_unnamed_rows_in_order_with_independent_states() {
        let choices = extract(&[
            node(2, "AXRadioButton", " Same ", "other", "1"),
            node(2, "AXRadioButton", "", "Same", "0"),
            node(2, "AXCheckBox", "", "", " TRUE "),
            node(2, "AXCheckBox", "", "", "false"),
            node(2, "AXCheckBox", "Mixed", "", "2"),
            node(2, "AXRadioButton", "0", "", ""),
            node(2, "AXRadioButton", "", "", "unknown"),
        ]);
        let rows: Vec<_> = choices
            .iter()
            .map(|c| (c.kind, c.label.as_str(), c.selected))
            .collect();
        assert_eq!(
            rows,
            [
                ("radio", "Same", Some(true)),
                ("radio", "Same", Some(false)),
                ("checkbox", "", Some(true)),
                ("checkbox", "", Some(false)),
                ("checkbox", "Mixed", None),
                ("radio", "0", None),
                ("radio", "", None),
            ]
        );
    }

    #[test]
    fn filters_exact_chrome_labels_including_child_text() {
        let choices = extract(&[
            node(1, "AXRadioButton", "", "Attempt\u{a0}Close Attempt", "1"),
            node(1, "AXCheckBox", "Mark for Review", "", "0"),
            node(1, "AXCheckBox", "", "", "1"),
            node(2, "AXStaticText", "", "", "Full screen"),
            node(1, "AXButton", "Other", "", ""),
            node(1, "AXCheckBox", "Full screen mode", "", "0"),
            node(1, "AXRadioButton", "Full screen", "", "1"),
        ]);
        assert_eq!(choices.len(), 2);
        assert_eq!(choices[0].label, "Full screen mode");
        assert_eq!(choices[1].label, "Full screen");
    }

    #[test]
    fn joins_scoped_text_and_math_without_repeating_a_named_formula() {
        let choices = extract(&[
            node(3, "AXRadioButton", "", " ", "0"),
            node(4, "AXGroup", "", "", ""),
            node(5, "AXStaticText", "", "", "Area"),
            node(5, "AXMath", "", "πr²", ""),
            node(6, "AXStaticText", "", "", "π"),
            node(5, "AXStaticText", "cm²", "", ""),
            node(3, "AXStaticText", "", "", "outside"),
            node(3, "AXCheckBox", "", "", "1"),
            node(4, "AXMath", "", "", ""),
            node(5, "AXMathNumber", "", "", "0"),
            node(2, "AXStaticText", "", "", "footer"),
        ]);
        assert_eq!(choices.len(), 2);
        assert_eq!(choices[0].label, "Area πr² cm²");
        assert_eq!(choices[1].label, "0");
    }

    #[test]
    fn letter_markers_keep_accessible_descriptions_and_child_formulas() {
        let rows = extract(&[
            node(1, "AXRadioButton", "A.", "Rainfall", "0"),
            node(1, "AXRadioButton", "B", "", "1"),
            node(2, "AXMath", "", "πr²", ""),
            node(1, "AXRadioButton", "", "", "0"),
            node(2, "AXStaticText", "", "", "C"),
        ]);
        assert_eq!(rows[0].label, "A. Rainfall");
        assert_eq!(rows[1].label, "B πr²");
        assert!(incomplete(&rows[2].label));
    }

    #[test]
    fn nested_controls_keep_their_own_labels() {
        let choices = extract(&[
            node(1, "AXRadioButton", "", "", "1"),
            node(2, "AXCheckBox", "", "", "0"),
            node(3, "AXStaticText", "", "", "inner"),
            node(2, "AXStaticText", "", "", "outer"),
            node(1, "AXRadioButton", "named", "", "0"),
            node(2, "AXStaticText", "", "", "named"),
        ]);
        assert_eq!(choices.len(), 3);
        assert_eq!(choices[0].label, "outer");
        assert_eq!(choices[1].label, "inner");
        assert_eq!(choices[2].label, "named");
    }
}
