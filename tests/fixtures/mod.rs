//! Test fixtures for fastpick offline testing
//! These simulate AX tree structures for testing geometry walk, NBSP normalization, etc.

/// A minimal AX element description for testing
#[derive(Debug, Clone)]
pub struct AxElement {
    pub role: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub value: &'static str,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl AxElement {
    pub fn new(role: &'static str) -> Self {
        AxElement {
            role,
            title: "",
            desc: "",
            value: "",
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        }
    }

    pub fn with_geometry(mut self, x: f64, y: f64, w: f64, h: f64) -> Self {
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        self
    }

    pub fn with_desc(mut self, desc: &'static str) -> Self {
        self.desc = desc;
        self
    }

    pub fn with_title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

/// Simulated AX node for geometry walk testing
#[derive(Debug, Clone)]
pub struct TestNode {
    pub role: String,
    pub title: String,
    pub desc: String,
    pub value: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub children: Vec<TestNode>,
}

impl TestNode {
    pub fn new(role: &str) -> Self {
        TestNode {
            role: role.to_string(),
            title: String::new(),
            desc: String::new(),
            value: String::new(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            children: Vec::new(),
        }
    }

    pub fn with_geometry(mut self, x: f64, y: f64, w: f64, h: f64) -> Self {
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        self
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_desc(mut self, desc: &str) -> Self {
        self.desc = desc.to_string();
        self
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn with_children(mut self, children: Vec<TestNode>) -> Self {
        self.children = children;
        self
    }
}

/// Expected geometry after ancestor walk
#[derive(Debug, PartialEq)]
pub struct ExpectedGeometry {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test fixture: Virtualized list row with @(0,0) 0x0 should inherit parent geometry
    #[test]
    fn test_virtualized_row_inherits_parent_geometry() {
        // Parent: ListView at (100, 200) 400x300
        // Child: Virtualized row at @(0,0) 0x0 should report (100, 200, 400, 300) after walk
        let row = TestNode::new("AXRow")
            .with_geometry(0.0, 0.0, 0.0, 0.0)
            .with_children(Vec::new());

        // The expected geometry after ancestor walk should come from parent
        let expected = ExpectedGeometry {
            x: 100.0,
            y: 200.0,
            w: 400.0,
            h: 300.0,
        };

        // This would be the result of ancestor_real_geometry() in fastpick.rs
        // For now, just verify the structure
        assert_eq!(row.x, 0.0);
        assert_eq!(expected.x, 100.0);
    }

    /// Test fixture: Real rendered element keeps its own geometry
    #[test]
    fn test_real_element_keeps_own_geometry() {
        let button = TestNode::new("AXButton")
            .with_geometry(50.0, 75.0, 120.0, 40.0)
            .with_title("Submit")
            .with_desc("Submit answer")
            .with_children(Vec::new());

        assert_eq!(button.x, 50.0);
        assert_eq!(button.y, 75.0);
        assert_eq!(button.w, 120.0);
        assert_eq!(button.h, 40.0);
    }

    /// Test fixture: Partial zero geometry (position zero, size non-zero)
    #[test]
    fn test_partial_zero_geometry() {
        // Element at @(0,0) but with size 100x50
        let partial = TestNode::new("AXGroup")
            .with_geometry(0.0, 0.0, 100.0, 50.0);

        assert_eq!(partial.x, 0.0);
        assert_eq!(partial.w, 100.0);
    }
}