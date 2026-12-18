//! A read-only view of one foreground Student question. Only use text that
//! macOS provides. An incomplete tree should produce an explicit gap.
use super::{choices, diagrams, json_string, normalize_whitespace, Node};

struct Question {
    heading: String,
    instruction: String,
    stem: String,
    choices: Vec<choices::Choice>,
    diagrams: Vec<Option<String>>,
    review: Vec<&'static str>,
}

fn text(node: &Node) -> &str {
    if node.role != "AXStaticText" {
        return "";
    }
    [&node.value, &node.title, &node.desc]
        .into_iter()
        .find(|s| !s.trim().is_empty())
        .map_or("", String::as_str)
}

// A heading may be split across up to four runs, e.g. QUESTION, 2, OF, 3.
fn heading(nodes: &[Node]) -> Option<(String, usize)> {
    if !text(nodes.first()?)
        .split_whitespace()
        .next()?
        .eq_ignore_ascii_case("question")
    {
        return None;
    }
    let mut words = Vec::new();
    for (i, node) in nodes.iter().take(4).enumerate() {
        let label = text(node);
        if label.is_empty() {
            return None;
        }
        words.extend(label.split_whitespace().take(5));
        if words.len() > 4 {
            return None;
        }
        if let [_, current, of, total] = words.as_slice() {
            let n = current.parse::<usize>().ok()?;
            let count = total.parse::<usize>().ok()?;
            return (of.eq_ignore_ascii_case("of") && n > 0 && n <= count)
                .then(|| (words.join(" "), i + 1));
        }
    }
    None
}

fn instruction(s: &str) -> bool {
    [
        "CHOOSE ONE ANSWER",
        "SELECT ALL THAT APPLY",
        "CHOOSE ALL THAT APPLY",
        "SELECT ONE ANSWER",
    ]
    .iter()
    .any(|cue| normalize_whitespace(s).eq_ignore_ascii_case(cue))
}

fn scope(nodes: &[Node]) -> Option<(String, &[Node])> {
    let mut cue = None;
    for (i, node) in nodes.iter().enumerate() {
        let label = text(node).trim();
        if label.is_empty() {
            continue;
        }
        if label == "Problem" {
            let rest = &nodes[i + 1..];
            if let Some(end) = rest.iter().position(|n| {
                let t = text(n).trim();
                t == "Saves automatically" || t.starts_with("Saves automatically ·")
            }) {
                if end > 0 && rest[end..].iter().any(|n| text(n).trim() == "Live preview") {
                    return Some(("Problem".into(), &rest[..end]));
                }
            }
        }
        if cue.is_none() && instruction(label) {
            cue = Some(i);
        }
        if let Some((title, runs)) = heading(&nodes[i..]) {
            return Some((title, body(nodes, i, runs)));
        }
    }
    let start = cue?;
    let section = body(nodes, start, 0);
    // The wording alone can appear on an instructions page.
    Some(("Question".into(), section))
}

fn body(nodes: &[Node], start: usize, runs: usize) -> &[Node] {
    let mut depth = nodes[start].depth;
    // A heading wrapper can be one level deeper than the body it introduces.
    if start > 0 && nodes[start - 1].role == "AXHeading" {
        depth = nodes[start - 1].depth;
    }
    let rest = &nodes[start + runs..];
    let end = rest.iter().enumerate().position(|(i, n)| {
        n.depth < depth
            || heading(&rest[i..]).is_some()
            || matches!(
                text(n).trim(),
                "Pick an option." | "Answer saved" | "Finish this session?"
            )
            || (n.role == "AXButton"
                && ["Next question", "Previous question", "Finish assessment"]
                    .iter()
                    .any(|name| super::matches_exact(n, name)))
    });
    &rest[..end.unwrap_or(rest.len())]
}

fn read(nodes: &[Node]) -> Result<Question, &'static str> {
    let (heading, section) =
        scope(nodes).ok_or("no recognizable Student question or web problem")?;
    let web = heading == "Problem";
    let choices = if web {
        vec![]
    } else {
        choices::extract(section)
    };
    if heading == "Question" && choices.is_empty() {
        return Err("instructions without accessible question controls");
    }
    let stem_end = choices.first().map_or(section.len(), |c| c.offset);
    let mut stem = String::new();
    let mut cue = String::new();
    let mut skip = None;
    let mut inline = false;
    for (index, n) in section[..stem_end].iter().enumerate() {
        if skip.is_some_and(|depth| n.depth > depth) {
            continue;
        }
        skip = None;
        if matches!(n.role.as_str(), "AXRadioButton" | "AXCheckBox" | "AXButton") {
            skip = Some(n.depth);
            continue;
        }
        let formula;
        let run = if diagrams::is_diagram(&n.role) {
            skip = Some(n.depth);
            if !n.role.starts_with("AXMath") {
                continue;
            }
            formula = diagrams::first(&section[index..stem_end]);
            normalize_whitespace(formula.as_deref().unwrap_or("[formula unavailable]"))
        } else {
            normalize_whitespace(text(n))
        };
        let s = run.trim();
        if s.is_empty() {
            continue;
        }
        if !web && stem.is_empty() && instruction(s) {
            cue = s.to_owned();
            continue;
        }
        // Preserve inline AX fragments and distinct paragraphs without
        // inventing operators between adjacent mathematical symbols.
        let symbol = s.chars().count() == 1;
        if !stem.is_empty()
            && !stem.ends_with(char::is_whitespace)
            && !run.starts_with(char::is_whitespace)
            && !(inline && symbol)
        {
            stem.push('\n');
        }
        stem.push_str(&run);
        inline = symbol;
    }
    let stem = stem.trim().to_owned();
    let diagrams = diagrams::describe(section);
    if stem.is_empty() && diagrams.is_empty() && choices.is_empty() {
        return Err("question has no accessible content");
    }
    let mut review = Vec::new();
    if stem.is_empty() {
        review.push("missing_stem");
    }
    if !web && choices.is_empty() {
        review.push("no_choice_controls");
    }
    if choices.iter().any(|c| choices::incomplete(&c.label)) {
        review.push("check_choice_labels");
    }
    if diagrams.iter().any(Option::is_none) {
        review.push("missing_diagram_text");
    }
    if diagrams.iter().flatten().any(|text| text.ends_with('…')) {
        review.push("check_diagram_length");
    }
    Ok(Question {
        heading,
        instruction: cue,
        stem,
        choices,
        diagrams,
        review,
    })
}

fn selected(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    }
}

impl Question {
    fn json(&self) -> String {
        let choices = self
            .choices
            .iter()
            .map(|c| {
                format!(
                    r#"{{"kind":"{}","label":{},"selected":{}}}"#,
                    c.kind,
                    json_string(&c.label),
                    selected(c.selected)
                )
            })
            .collect::<Vec<_>>();
        let diagrams = self
            .diagrams
            .iter()
            .map(|label| label.as_deref().map_or_else(|| "null".into(), json_string))
            .collect::<Vec<_>>();
        format!(
            r#"{{"heading":{},"instruction":{},"stem":{},"choices":[{}],"diagrams":[{}],"review":[{}]}}"#,
            json_string(&self.heading),
            json_string(&self.instruction),
            json_string(&self.stem),
            choices.join(","),
            diagrams.join(","),
            super::json_strings(&self.review)
        )
    }
}

pub(super) fn show(nodes: &[Node], json: bool) -> Result<(), String> {
    let q = read(nodes)?;
    if json {
        println!("{}", q.json());
        return Ok(());
    }
    println!("{}", q.heading);
    if !q.instruction.is_empty() {
        println!("{}", q.instruction);
    }
    println!("{}", q.stem);
    for c in q.choices {
        let state = match c.selected {
            Some(true) => "selected",
            Some(false) => "unselected",
            None => "unknown",
        };
        println!("[{} / {state}] {}", c.kind, c.label);
    }
    for d in q.diagrams {
        println!(
            "[diagram] {}",
            d.as_deref().unwrap_or("(no accessible description)")
        );
    }
    if !q.review.is_empty() {
        println!("[review] {}", q.review.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(depth: usize, role: &str, title: &str, value: &str) -> Node {
        Node {
            depth,
            role: role.into(),
            title: title.into(),
            desc: String::new(),
            value: value.into(),
            ..Node::default()
        }
    }

    fn line(depth: usize, value: &str) -> Node {
        node(depth, "AXStaticText", "", value)
    }

    #[test]
    fn recognizes_only_question_and_web_fixtures() {
        let mut checked = 0;
        for entry in include_str!("tools/fixtures/expected.tsv").lines() {
            if entry.is_empty() || entry.starts_with('#') {
                continue;
            }
            let (name, state) = entry.split_once('\t').unwrap();
            let content = std::fs::read_to_string(format!("tools/fixtures/{name}.txt")).unwrap();
            let nodes: Vec<_> = content.lines().map(|s| line(1, s)).collect();
            match state {
                "attempt_mcq" => {
                    let q = read(&nodes).unwrap();
                    // Flattened text is readable, but contains no control states.
                    assert!(q.stem.contains("D. <span>"));
                    assert_eq!(q.review, ["no_choice_controls"]);
                }
                "attempt_web" => {
                    let q = read(&nodes).unwrap();
                    assert!(q.stem.starts_with("Create a complete HTML5"));
                    assert!(q.stem.ends_with("https://www.wildlifesafari.com"));
                    assert!(!q.stem.contains("Live preview"));
                    assert!(q.review.is_empty());
                }
                _ => assert!(read(&nodes).is_err(), "{name}"),
            }
            checked += 1;
        }
        assert!(checked >= 11);
    }

    #[test]
    fn reads_the_four_fixture_labels_when_exposed_as_radio_controls() {
        let mut nodes: Vec<_> = include_str!("tools/fixtures/attempt_mcq.txt")
            .lines()
            .map(|s| line(1, s))
            .collect();
        // Reconstruct the control roles lost in the classifier's text fixture.
        for n in nodes.iter_mut().rev().take(4) {
            n.role = "AXRadioButton".into();
            n.title = std::mem::take(&mut n.value);
        }
        let q = read(&nodes).unwrap();
        assert_eq!(q.heading, "QUESTION 2 OF 3");
        assert_eq!(q.instruction, "CHOOSE ONE ANSWER");
        assert_eq!(
            q.stem,
            "Which HTML element is commonly used to group larger sections of content?"
        );
        assert_eq!(
            q.choices
                .iter()
                .map(|c| c.label.as_str())
                .collect::<Vec<_>>(),
            ["A. <section>", "B. <div>", "C. <group>", "D. <span>"]
        );
        assert!(q.review.is_empty());
    }

    #[test]
    fn scopes_split_headings_stems_and_controls_to_one_group() {
        let q = read(&[
            node(2, "AXRadioButton", "Attempt Close Attempt", "1"),
            node(2, "AXButton", "First line: Submitted", ""),
            node(3, "AXGroup", "", ""),
            node(4, "AXHeading", "", ""),
            line(5, "QUESTION"),
            line(5, "2"),
            line(5, "OF\u{a0}3"),
            line(4, "SELECT ALL THAT APPLY"),
            node(4, "AXCheckBox", "Mark for Review", "0"),
            node(4, "AXButton", "", ""),
            line(5, "First line: Submitted"),
            line(4, "First line"),
            line(4, "Given "),
            line(4, "𝑃"),
            line(4, "("),
            line(4, "𝑛"),
            line(4, ")"),
            line(4, " is true."),
            node(4, "AXCheckBox", "One", "1"),
            node(4, "AXCheckBox", "Two", "0"),
            node(3, "AXGroup", "", ""),
            node(4, "AXCheckBox", "Unrelated", "0"),
            node(4, "AXImage", "Unrelated", ""),
        ])
        .unwrap();
        assert_eq!(q.stem, "First line\nGiven 𝑃(𝑛) is true.");
        assert_eq!(q.heading, "QUESTION 2 OF 3");
        assert_eq!(q.choices.len(), 2);
        assert_eq!(q.choices[0].selected, Some(true));
        assert_eq!(q.choices[1].selected, Some(false));
        assert!(q.diagrams.is_empty());
        assert!(q.review.is_empty());
    }

    #[test]
    fn no_inference_for_missing_diagrams_letter_labels_or_unreported_state() {
        let q = read(&[
            line(1, "QUESTION 1 OF 1"),
            line(1, "Find \"x\"."),
            node(1, "AXImage", "Plot", ""),
            node(1, "AXImage", "figure.png", ""),
            node(1, "AXRadioButton", "A", ""),
            node(1, "AXRadioButton", "", "0"),
        ])
        .unwrap();
        assert_eq!(
            q.json(),
            r#"{"heading":"QUESTION 1 OF 1","instruction":"","stem":"Find \"x\".","choices":[{"kind":"radio","label":"A","selected":null},{"kind":"radio","label":"","selected":false}],"diagrams":["Plot",null],"review":["check_choice_labels","missing_diagram_text"]}"#
        );
    }

    #[test]
    fn keeps_named_formula_in_place_and_attaches_image_only_choices() {
        let q = read(&[
            line(1, "QUESTION 1 OF 2"),
            node(1, "AXButton", "Progress", ""),
            node(2, "AXImage", "Sidebar", ""),
            line(1, "Match "),
            node(1, "AXMath", "x²", ""),
            line(2, "x"),
            line(2, "2"),
            line(1, " to the graph."),
            node(1, "AXRadioButton", "A", "0"),
            node(2, "AXFigure", "Rising curve", ""),
            node(1, "AXRadioButton", "B", "0"),
            node(2, "AXImage", "Falling curve", ""),
        ])
        .unwrap();
        assert_eq!(q.stem, "Match x² to the graph.");
        assert_eq!(q.choices[0].label, "A Rising curve");
        assert_eq!(q.choices[1].label, "B Falling curve");
        assert_eq!(q.diagrams.len(), 3);
        assert!(q.review.is_empty());
    }

    #[test]
    fn rejects_fragmentary_pages_and_impossible_counts() {
        assert!(read(&[
            line(1, "CHOOSE ONE ANSWER"),
            line(1, "an instruction"),
            node(1, "AXCheckBox", "Mark for review", "0"),
        ])
        .is_err());
        for lines in [
            ["Problem", "outside", "Live preview"],
            ["QUESTION 4 OF 3", "outside", "Answer saved"],
            ["QUESTION 0 OF 1", "outside", ""],
            ["CHOOSE ONE ANSWER", "outside", ""],
            ["QUESTION 1 OF 2", "Answer saved", "outside"],
        ] {
            assert!(read(&lines.map(|s| line(1, s))).is_err());
        }
    }

    #[test]
    fn cue_without_number_ends_before_next_button() {
        let q = read(&[
            line(2, "SELECT ALL THAT APPLY"),
            line(2, "What changed?"),
            node(2, "AXCheckBox", "Wind", "1"),
            node(2, "AXButton", "Next question", ""),
            node(2, "AXCheckBox", "Outside", "1"),
        ])
        .unwrap();
        assert_eq!(q.choices.len(), 1);
        assert_eq!(q.stem, "What changed?");
    }

    #[test]
    fn stops_at_next_question_or_saved_footer() {
        for boundary in ["Question 2 of 2", "Answer saved", "Pick an option."] {
            let q = read(&[
                line(1, "Question 1 of 2"),
                line(1, "First"),
                node(1, "AXRadioButton", "First option", "1"),
                line(1, boundary),
                line(1, "Second"),
                node(1, "AXRadioButton", "Other", "1"),
            ])
            .unwrap();
            assert_eq!(q.choices.len(), 1);
            assert_eq!(q.stem, "First");
        }
    }
}
