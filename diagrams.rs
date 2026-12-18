use super::Node;

const MAX_CHARS: usize = 320;

/// Return one entry per outermost diagram, including unlabeled ones.
/// Visibility comes from the caller's scoped slice, even without geometry.
pub(super) fn describe(nodes: &[Node]) -> Vec<Option<String>> {
    let mut descriptions = Vec::new();
    let mut remaining = nodes;
    while let Some(start) = remaining
        .iter()
        .position(|n| is_diagram(&n.role) || n.role == "AXButton")
    {
        let (diagram, tail) = split_subtree(&remaining[start..]);
        if diagram[0].role != "AXButton" {
            descriptions.push(alternative(diagram));
        }
        remaining = tail;
    }
    descriptions
}

// In document order, the first node at the same or a shallower depth
// starts a different subtree. No assumption about the initial depth.
fn split_subtree(nodes: &[Node]) -> (&[Node], &[Node]) {
    let depth = nodes[0].depth;
    let children = nodes[1..].iter().take_while(|n| n.depth > depth).count();
    nodes.split_at(1 + children)
}

pub(super) fn first(nodes: &[Node]) -> Option<String> {
    let root = nodes.first()?;
    if !is_diagram(&root.role) {
        return None;
    }
    alternative(split_subtree(nodes).0)
}

pub(super) fn is_diagram(role: &str) -> bool {
    matches!(
        role,
        "AXFigure"
            | "AXImage"
            | "AXGraphic"
            | "AXChart"
            | "AXDiagram"
            | "AXGraphicsDocument"
            | "AXGraphicsObject"
            | "AXGraphicsSymbol"
            | "AXSVGRoot"
            | "AXCanvas"
    ) || role.starts_with("AXMath")
}

fn alternative(mut nodes: &[Node]) -> Option<String> {
    let math = nodes[0].role.starts_with("AXMath");
    let separator = if math { " " } else { " — " };
    let mut parts = Vec::new();
    let mut chars = 0;
    while let Some((node, rest)) = nodes.split_first() {
        let subtree = nodes;
        nodes = rest;
        let text = match node.role.as_str() {
            "AXStaticText" | "AXLabel" | "AXCaption" | "AXFigCaption" | "AXFigureCaption"
            | "AXHeading" => label([&node.value, &node.title, &node.desc]),
            "AXButton" | "AXCheckBox" | "AXRadioButton" | "AXMenuItem" | "AXTextField" => {
                // Text in an embedded control describes that control.
                nodes = split_subtree(subtree).1;
                continue;
            }
            // A formula in a figure contributes a single fragment. Inside
            // the formula, keep repeated operands and infer no operators.
            role if !math && role.starts_with("AXMath") => {
                let (expression, tail) = split_subtree(subtree);
                nodes = tail;
                alternative(expression)
            }
            role if is_diagram(role) => {
                let name = label([&node.desc, &node.title, &node.value]);
                if name.is_some() && role.starts_with("AXMath") {
                    nodes = split_subtree(subtree).1;
                }
                name
            }
            _ => None,
        };
        let Some(text) = text else { continue };
        if !math && parts.contains(&text) {
            continue;
        }
        if !parts.is_empty() {
            chars += separator.chars().count();
        }
        chars += text.chars().count();
        parts.push(text);
        if chars > MAX_CHARS {
            let mut short: String = parts.join(separator).chars().take(MAX_CHARS - 1).collect();
            short.push('…');
            return Some(short);
        }
    }
    (!parts.is_empty()).then(|| parts.join(separator))
}

fn label(fields: [&str; 3]) -> Option<String> {
    const GENERIC: &[&str] = &[
        "image",
        "img",
        "picture",
        "photo",
        "graphic",
        "figure",
        "chart",
        "diagram",
        "math",
        "math expression",
        "equation",
        "formula",
        "canvas",
        "caption",
        "unlabeled",
        "unlabeled image",
        "untitled",
        "icon",
        "static text",
    ];
    const EXTENSIONS: &[&str] = &[
        "png", "jpg", "jpeg", "jfif", "gif", "svg", "svgz", "webp", "bmp", "tif", "tiff", "avif",
        "heic", "heif", "ico", "pdf",
    ];
    fields.into_iter().find_map(|raw| {
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let lower = text.to_ascii_lowercase();
        let stem = lower.trim_end_matches(|c: char| c.is_ascii_digit() || " #_-.:".contains(c));
        if text.is_empty() || GENERIC.contains(&stem.strip_prefix("ax").unwrap_or(stem)) {
            return None;
        }
        // A resource name or URL isn't a text alternative, even in AXDescription.
        let path = lower.split(['?', '#']).next().unwrap_or_default();
        if lower.contains("://")
            || lower.starts_with("data:image/")
            || lower.starts_with("blob:")
            || path
                .rsplit_once('.')
                .is_some_and(|(_, ext)| EXTENSIONS.contains(&ext))
        {
            return None;
        }
        Some(text)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(depth: usize, role: &str, desc: &str) -> Node {
        Node {
            depth,
            role: role.into(),
            desc: desc.into(),
            title: String::new(),
            value: String::new(),
            ..Node::default()
        }
    }

    fn text(depth: usize, value: &str) -> Node {
        let mut child = node(depth, "AXStaticText", "");
        child.value = value.into();
        child
    }

    #[test]
    fn keeps_document_order_and_unlabeled_entries() {
        let nodes = [
            node(4, "AXGraphic", "North trail"),
            node(4, "AXImage", ""),
            node(3, "AXMath", "x² + y²"),
            node(3, "AXChart", "North trail"),
            node(3, "AXFigure", "figure"),
        ];
        assert_eq!(
            describe(&nodes),
            [
                Some("North trail".into()),
                None,
                Some("x² + y²".into()),
                Some("North trail".into()),
                None,
            ]
        );
    }

    #[test]
    fn combines_nested_alt_and_caption_once_and_stops_at_sibling() {
        let nodes = [
            node(3, "AXFigure", "Figure"),
            node(4, "AXGroup", ""),
            node(5, "AXImage", "Trail\u{a0}map"),
            node(5, "AXImage", "map.svg"),
            node(4, "AXCaption", "Elevation in metres"),
            text(5, "Elevation  in\nmetres"),
            text(3, "Outside the figure"),
            node(3, "AXImage", "Trail map"),
        ];
        assert_eq!(
            describe(&nodes),
            [
                Some("Trail map — Elevation in metres".into()),
                Some("Trail map".into())
            ]
        );
    }

    #[test]
    fn uses_only_text_inside_the_diagram() {
        let nodes = [
            text(2, "Figure showing rain"),
            node(2, "AXImage", "IMG_0123.PNG"),
            text(2, "Possible caption"),
            node(2, "AXChart", "chart"),
            node(3, "AXGroup", ""),
            text(4, "Annual rainfall"),
            node(3, "AXButton", "Zoom"),
            text(4, "Zoom"),
        ];
        assert_eq!(describe(&nodes), [None, Some("Annual rainfall".into())]);
        assert!(describe(&[]).is_empty());
    }

    #[test]
    fn preserves_repeated_operands_and_reads_named_math_once() {
        let nodes = [
            node(2, "AXMath", "Math"),
            text(3, "x"),
            text(3, "+"),
            text(3, "x"),
            node(2, "AXFigure", ""),
            node(3, "AXMath", "x²"),
            text(4, "x"),
            text(4, "2"),
            text(3, "Area"),
            node(2, "AXFigure", "Figure 2"),
            node(3, "AXMath", ""),
            text(4, "5"),
            text(4, "×"),
            text(4, "5"),
        ];
        assert_eq!(
            describe(&nodes),
            [
                Some("x + x".into()),
                Some("x² — Area".into()),
                Some("5 × 5".into())
            ]
        );
    }

    #[test]
    fn bounds_long_descriptions_without_losing_the_next_image() {
        let nodes = [
            node(1, "AXChart", &"Δ".repeat(500)),
            node(2, "AXImage", "Nested"),
            node(1, "AXImage", "Coastline"),
        ];
        let descriptions = describe(&nodes);
        let chart = descriptions[0].as_deref().unwrap();
        assert!(chart.ends_with('…'));
        assert_eq!(chart.chars().count(), 320);
        assert_eq!(descriptions[1].as_deref(), Some("Coastline"));
    }

    #[test]
    fn skips_placeholders_and_resources_before_trying_other_fields() {
        let mut image = node(0, "AXImage", "  IMAGE  ");
        image.title = "assets/plot.jpeg?size=2".into();
        image.value = "  Tide\n  levels  ".into();
        let mut graphic = node(0, "AXGraphic", "data:image/png;base64,AAAA");
        graphic.title = "Harbour".into();
        let nodes = [
            image,
            graphic,
            node(0, "AXFigure", "file:///tmp/a.svg"),
            node(0, "AXImage", "https://example.invalid/asset/42"),
            node(0, "AXChart", "plot.WEBP#v1"),
        ];
        assert_eq!(
            describe(&nodes),
            [
                Some("Tide levels".into()),
                Some("Harbour".into()),
                None,
                None,
                None
            ]
        );
    }
}
