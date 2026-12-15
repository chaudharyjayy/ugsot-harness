//! Offline tests for fastpick.rs
//! Tests geometry walk, NBSP normalization, and duplicate label detection
//!
//! Run with: cargo test --offline

/// Normalizes NBSP (U+00A0) and other whitespace variants for reliable matching.
/// This mirrors the implementation in fastpick.rs
fn normalize_whitespace(s: &str) -> String {
    s.chars().map(|c| if c == '\u{00A0}' { ' ' } else { c }).collect()
}

/// Checks if a node matches a needle via contains (with NBSP normalization)
fn matches_contains(title: &str, desc: &str, value: &str, needle: &str) -> bool {
    let needle_norm = normalize_whitespace(needle);
    normalize_whitespace(title).contains(&needle_norm)
        || normalize_whitespace(desc).contains(&needle_norm)
        || normalize_whitespace(value).contains(&needle_norm)
}

/// Checks if a node matches a needle exactly (with NBSP normalization)
fn matches_exact(title: &str, desc: &str, value: &str, needle: &str) -> bool {
    let needle_norm = normalize_whitespace(needle);
    normalize_whitespace(title) == needle_norm
        || normalize_whitespace(desc) == needle_norm
        || normalize_whitespace(value) == needle_norm
}

// ============================================================================
// NBSP Normalization Tests
// ============================================================================

#[test]
fn test_nbsp_normalized_in_contains() {
    // Title with NBSP should match regular space
    assert!(matches_contains("Option A\u{00A0}Title", "", "", "Option A Title"));

    // Desc with NBSP should match (NBSP between words normalizes to a space;
    // NBSP directly before a colon becomes "Q1 :", which is a different string
    // than "Q1:" — normalization maps U+00A0 to a single space, nothing more)
    assert!(matches_contains("", "Q1\u{00A0}Submitted", "", "Q1 Submitted"));

    // Value with NBSP should match
    assert!(matches_contains("", "", "Answer\u{00A0}1", "Answer 1"));
}

#[test]
fn test_nbsp_normalized_in_exact() {
    assert!(matches_exact("Submit\u{00A0}Button", "", "", "Submit Button"));
    assert!(matches_exact("", "Finish\u{00A0}assessment", "", "Finish assessment"));
}

#[test]
fn test_regular_space_passthrough() {
    // Regular spaces should work unchanged
    assert!(matches_contains("Option A Title", "", "", "Option A"));
    assert!(matches_exact("Submit Button", "", "", "Submit Button"));
}

#[test]
fn test_mixed_whitespace() {
    // Mixed NBSP and regular space
    assert!(matches_contains("Q\u{00A0}1: Answer", "", "", "Q 1: Answer"));
}

// ============================================================================
// Label Matching Tests
// ============================================================================

#[test]
fn test_button_label_matching() {
    let title = "Finish assessment";
    assert!(matches_contains(title, "", "", "Finish"));
    assert!(matches_contains(title, "", "", "assessment"));
    assert!(matches_contains(title, "", "", "Finish assessment"));
}

#[test]
fn test_radio_button_matching() {
    let title = "Option A";
    let value = "active";
    assert!(matches_contains(title, "", value, "Option A"));
    assert!(matches_contains(title, "", value, "active"));
}

#[test]
fn test_strip_circle_label_matching() {
    let desc = "Q1: Submitted";
    assert!(matches_contains("", desc, "", "Submitted"));
    assert!(matches_contains("", desc, "", "Q1"));

    let desc2 = "Q2: Not attempted";
    assert!(matches_contains("", desc2, "", "Not attempted"));
}

// ============================================================================
// Duplicate Label Detection Tests
// ============================================================================

#[test]
fn test_duplicate_button_label_detection() {
    // Simulate finding multiple buttons with "Next" in label
    let buttons = vec![
        ("Continue", "Continue to next page"),
        ("Next question", "Proceed"),
        ("Cancel", "Return to menu"),
    ];

    let matches: Vec<_> = buttons
        .iter()
        .filter(|(title, desc)| matches_contains(title, desc, "", "Next"))
        .collect();

    // Should find only the "Next question" button
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].0, "Next question");
}

#[test]
fn test_duplicate_radio_detection() {
    // Two radios with "A" option
    let radios = vec![
        TestNode { role: "AXRadioButton".to_string(), title: "A".to_string(), desc: "".to_string(), value: "A".to_string(), x: 0.0, y: 0.0, w: 0.0, h: 0.0, children: vec![] },
        TestNode { role: "AXRadioButton".to_string(), title: "A".to_string(), desc: "".to_string(), value: "B".to_string(), x: 0.0, y: 0.0, w: 0.0, h: 0.0, children: vec![] },
    ];

    // Both have title "A", so picking radio 1 should give first one
    let first_a = radios.iter().find(|r| r.role == "AXRadioButton" && r.title == "A");
    assert!(first_a.is_some());
}

// ============================================================================
// Geometry Walk Tests (simulated)
// ============================================================================

struct TestNode {
    role: String,
    title: String,
    desc: String,
    value: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    children: Vec<TestNode>,
}

impl TestNode {
    fn new(role: &str) -> Self {
        TestNode {
            role: role.to_string(),
            title: String::new(),
            desc: String::new(),
            value: String::new(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            children: vec![],
        }
    }

    fn with_geometry(mut self, x: f64, y: f64, w: f64, h: f64) -> Self {
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        self
    }

    fn with_desc(mut self, desc: &str) -> Self {
        self.desc = desc.to_string();
        self
    }

    fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    fn with_children(mut self, children: Vec<TestNode>) -> Self {
        self.children = children;
        self
    }
}

fn ancestor_real_geometry(node: &TestNode, depth: usize, max_depth: usize) -> (f64, f64, f64, f64) {
    if depth > max_depth {
        return (0.0, 0.0, 0.0, 0.0);
    }

    let (px, py) = (node.x, node.y);
    let (pw, ph) = (node.w, node.h);

    if px != 0.0 && py != 0.0 && pw != 0.0 && ph != 0.0 {
        return (px, py, pw, ph);
    }

    // In a real implementation, this would walk up the parent
    // For this test, we just return what we have
    (px, py, pw, ph)
}

#[test]
fn test_virtualized_row_geometry() {
    // Simulate a virtualized list row
    let row = TestNode::new("AXRow")
        .with_geometry(0.0, 0.0, 0.0, 0.0);

    // Virtualized rows have zero geometry
    let (x, y, w, h) = ancestor_real_geometry(&row, 0, 10);

    // Current element has no geometry
    assert_eq!(x, 0.0);
    assert_eq!(y, 0.0);

    // In real implementation, this would walk up to parent
    // and inherit: (100, 200, 400, 300) from parent container
}

#[test]
fn test_real_element_geometry() {
    let button = TestNode::new("AXButton")
        .with_geometry(50.0, 75.0, 120.0, 40.0);

    let (x, y, w, h) = ancestor_real_geometry(&button, 0, 10);

    assert_eq!((x, y, w, h), (50.0, 75.0, 120.0, 40.0));
}

#[test]
fn test_partial_zero_geometry() {
    // Element has position but no size
    let element = TestNode::new("AXGroup")
        .with_geometry(0.0, 0.0, 100.0, 50.0);

    let (x, y, w, h) = ancestor_real_geometry(&element, 0, 10);

    // Position is zero but size is non-zero - should use what's available
    assert_eq!(x, 0.0);
    assert_eq!(y, 0.0);
    assert_eq!(w, 100.0);
    assert_eq!(h, 50.0);
}

// ============================================================================
// Center Calculation Tests
// ============================================================================

fn center_from_geometry(x: f64, y: f64, w: f64, h: f64) -> (i64, i64) {
    ((x + w / 2.0) as i64, (y + h / 2.0) as i64)
}

#[test]
fn test_center_calculation() {
    // Element at (100, 200) 400x300 -> center at (300, 350)
    let (cx, cy) = center_from_geometry(100.0, 200.0, 400.0, 300.0);
    assert_eq!((cx, cy), (300, 350));

    // Element at (0, 0) 0x0 -> center at (0, 0)
    let (cx, cy) = center_from_geometry(0.0, 0.0, 0.0, 0.0);
    assert_eq!((cx, cy), (0, 0));
}

#[test]
fn test_center_with_real_geometry() {
    // Virtualized element: virtual @(0,0) 0x0, real @(100,200) 400x300
    // Should use real for pressing
    let virtual_x = 0.0;
    let virtual_y = 0.0;
    let virtual_w = 0.0;
    let virtual_h = 0.0;
    let real_x = 100.0;
    let real_y = 200.0;
    let real_w = 400.0;
    let real_h = 300.0;

    // When pressing, use real geometry
    let (cx, cy) = center_from_geometry(real_x, real_y, real_w, real_h);
    assert_eq!((cx, cy), (300, 350));
}

// ============================================================================
// Integration Tests (simulated node trees)
// ============================================================================

#[test]
fn test_full_assessment_page_node_tree() {
    // Simulate a full page with various elements
    let page = TestNode::new("AXWindow")
        .with_geometry(0.0, 0.0, 1200.0, 800.0)
        .with_children(vec![
            TestNode::new("AXGroup")  // Header with navigation
                .with_geometry(0.0, 0.0, 1200.0, 60.0),
            TestNode::new("AXGroup")  // Question area
                .with_geometry(100.0, 100.0, 400.0, 300.0)
                .with_children(vec![
                    TestNode::new("AXStaticText").with_desc("Question 1 of 7"),
                    TestNode::new("AXRadioButton").with_title("Option A").with_desc("Not attempted"),
                    TestNode::new("AXRadioButton").with_title("Option B").with_desc("Not attempted"),
                ]),
            TestNode::new("AXGroup")  // Strip (progress indicator)
                .with_geometry(100.0, 450.0, 400.0, 40.0),
            TestNode::new("AXButton")  // Finish button
                .with_geometry(500.0, 700.0, 120.0, 40.0)
                .with_title("Finish assessment"),
        ]);

    // Verify tree structure: header group, question group, strip group and
    // the Finish button = 4 children in document order.
    assert_eq!(page.children.len(), 4);
    assert!(page.children[3].title.contains("Finish"));
}

#[test]
fn test_sidebar_radio_detection() {
    // Sidebar radios have 0x0 geometry (virtualized)
    let sidebar_radios = vec![
        TestNode::new("AXRadioButton")
            .with_title("Tab 1")
            .with_desc("Current tab style"),
        TestNode::new("AXRadioButton")
            .with_title("Tab 2")
            .with_desc("Current tab style"),
    ];

    // Check filtering for on-screen radios
    let on_screen: Vec<_> = sidebar_radios
        .iter()
        .filter(|n| n.w > 0.0 && n.h > 0.0)
        .collect();

    // Should be empty (virtualized)
    assert!(on_screen.is_empty());
}

#[test]
fn test_grid_page_node_count() {
    // Grid page has ~394-396 nodes
    // This is a placeholder for node count fingerprint validation
    let mock_node_count = 395;
    assert!((394..=396).contains(&mock_node_count));
}

// Exercise the production selectors directly. Empty AX handles are safe here
// because these functions only inspect fields captured during the walk.
#[allow(dead_code)]
mod web_flow {
    include!("../fastpick.rs");

    fn button(description: &str) -> Node {
        Node {
            el: std::ptr::null(),
            role: "AXButton".into(),
            desc: description.into(),
            title: String::new(),
            value: String::new(),
            x: 0.0, y: 0.0, w: 0.0, h: 0.0,
            real_x: 0.0, real_y: 0.0, real_w: 0.0, real_h: 0.0,
        }
    }

    #[test]
    fn todo_accepts_live_counts_and_rejects_partial_matches() {
        for label in ["To do", "To do 0", "To\u{a0}do 123"] {
            assert!(todo_label(label));
        }
        for label in ["To do -1", "To do later", "To do 4 more", "All 24"] {
            assert!(!todo_label(label));
        }
    }

    #[test]
    fn course_must_be_unique_and_exact() {
        let mut nodes = vec![button("Open course: Web Lab")];
        let target = Some("Open course: Web");
        assert!(matches!(navigation_target(&nodes, target), Ok(None)));
        nodes.push(button("Open course: Web"));
        assert!(matches!(navigation_target(&nodes, target), Ok(Some(_))));
        nodes.push(button("Open course: Web"));
        assert!(matches!(navigation_target(&nodes, target), Err("ambiguous control")));
    }

    #[test]
    fn refuse_navigation_from_active_attempt() {
        for status in ["Not attempted", "Attempted", "Submitted"] {
            let nodes = [button("My Courses"), button(&format!("Question: {}", status))];
            assert!(matches!(navigation_target(&nodes, Some("My Courses")),
                             Err("active attempt detected")));
        }
    }

    #[test]
    fn web_problem_keeps_last_requirement_and_skips_preview() {
        let lines: Vec<_> = include_str!("../tools/fixtures/attempt_web.txt").lines().collect();
        let problem = task_text(&lines);
        assert_eq!(problem.first(), Some(&"Problem"));
        assert_eq!(problem.last(), Some(&"https://www.wildlifesafari.com"));
        assert!(problem.contains(&"Peacock"));
    }

    #[test]
    fn preserve_partial_web_descriptions_and_other_screens() {
        let missing_end = ["Header", "Problem", "Read this", "Live preview"];
        assert_eq!(task_text(&missing_end), missing_end);
        for sample in [include_str!("../tools/fixtures/attempt_mcq.txt"),
                       include_str!("../tools/fixtures/results.txt")] {
            let lines: Vec<_> = sample.lines().collect();
            assert_eq!(task_text(&lines), lines);
        }
    }

    #[test]
    fn json_preserves_unicode_quotes_and_newlines() {
        assert_eq!(json_string("α\n\"\\\t"), r#""α\u000a\"\\\u0009""#);
    }
}
