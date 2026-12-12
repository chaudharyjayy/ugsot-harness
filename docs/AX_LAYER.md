# AX Layer (Accessibility) Fixes for uGSOT Harness

## Overview

This document describes the Accessibility (AX) layer fixes implemented in `fastpick.rs` for the uGSOT Student automation harness.

## Problem: Coordinate Gap in Virtualized Elements

### Issue
macOS Accessibility elements inside virtualized lists (like table rows, collection items) report their geometry as `@(0,0) 0x0` — that is, position at origin with zero width and height. This makes it impossible to calculate screen coordinates for clicking on specific items.

### Root Cause
Virtualized containers create lightweight proxy elements that inherit their geometry from the parent container. When iterating through Entire Contents, each row reports `(0,0,0,0)` because the actual rendering happens in a scrolled position that isn't exposed through the AXPosition/AXSize attributes.

### Solution: `ancestor_real_geometry()` Function

The fix walks up the AX tree via `AXParent` to find the first ancestor with non-zero geometry values:

```rust
fn ancestor_real_geometry(el: AXUIElementRef) -> (f64, f64, f64, f64)
```

**Algorithm:**
1. Start with the element itself
2. Check if AXPosition and AXSize are non-zero
3. If any value is zero, get AXParent and repeat
4. Stop when all four values are non-zero or at root/max depth
5. Return accumulated (x, y, w, h) values

### Key Insight
- **Virtualization**: List rows, collection items, table cells often report `@(0,0) 0x0`
- **Inheritance**: Position and size should be computed relative to the parent container
- **Walk Strategy**: Traverse upward until real coordinates are found

## NBSP Normalization

### Issue
AppleScript can send NBSP (U+00A0, Non-Breaking Space) instead of regular ASCII space (U+0020) when matching labels, causing string comparisons to fail.

### Solution: `normalize_whitespace()` Function

```rust
fn normalize_whitespace(s: &str) -> String
```

**Implementation:**
- Replaces U+00A0 (NBSP) with U+0020 (regular space)
- Returns normalized string for reliable matching

### Usage in Matching Functions

```rust
fn matches_contains(n: &Node, needle: &str) -> bool {
    let needle_norm = normalize_whitespace(needle);
    normalize_whitespace(&n.title).contains(&needle_norm)
        || normalize_whitespace(&n.desc).contains(&needle_norm)
        || normalize_whitespace(&n.value).contains(&needle_norm)
}

fn matches_exact(n: &Node, needle: &str) -> bool {
    let needle_norm = normalize_whitespace(needle);
    normalize_whitespace(&n.title) == needle_norm
        || normalize_whitespace(&n.desc) == needle_norm
        || normalize_whitespace(&n.value) == needle_norm
}
```

## Node Struct Extensions

The `Node` struct now tracks both virtual and real geometry:

```rust
struct Node {
    el: AXUIElementRef,
    role: String,
    title: String,
    desc: String,
    value: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    // Real geometry from ancestor walk (for virtualized elements)
    real_x: f64,
    real_y: f64,
    real_w: f64,
    real_h: f64,
}
```

## Center Calculation

The `center()` function now uses real geometry for virtualized elements:

```rust
fn center(n: &Node) -> (i64, i64) {
    let x = if n.x != 0.0 || n.w != 0.0 { n.x } else { n.real_x };
    let y = if n.y != 0.0 || n.h != 0.0 { n.y } else { n.real_y };
    let w = if n.w != 0.0 { n.w } else { n.real_w };
    let h = if n.h != 0.0 { n.h } else { n.real_h };
    ((x + w / 2.0) as i64, (y + h / 2.0) as i64)
}
```

## Usage in Commands

### `pick` Command - Filtering On-Screen Radios
The `pick` command now uses real geometry to filter out sidebar/tab radios that are 0x0 ghosts:

```rust
let on_screen: Vec<&Node> = nodes.iter().filter(|n| {
    n.role == "AXRadioButton"
        && (n.w > 0.0 && n.h > 0.0 || n.real_w > 0.0 && n.real_h > 0.0)
}).collect();
```

### `find` Command - Real Coordinates in Output
The `find` command reports center coordinates that work correctly for virtualized elements.

### `options`/`radios` Commands - Position Accuracy
These commands now report positions based on real geometry when virtual geometry is zero.

## Testing

The offline test suite (`tests/offline_tests.rs`) validates:
- Geometry walk function exists and is correct
- NBSP normalization is implemented
- Real geometry fields are present in Node struct
- Matching functions use normalization
- Center function uses real geometry
- Walk function calls ancestor_real_geometry

Run with:
```bash
./tests/offline_check.sh
```

## Node Count Fingerprints (Screen Classification)

The AX tree node counts can identify page types:
- **1-17 nodes**: Collapsed/skeleton screen
- **137 nodes**: Main sidebar open
- **394-396 nodes**: Question grid screen
- **1162-1174 nodes**: Subject page with content

## Security Considerations

- Only read-only AX traversal; no writes
- Requires Accessibility permission (AXError -25211 if missing)
- Electron app requires `AXEnhancedUserInterface=true` for full tree
- PID lookup via `pgrep` + exact `ps` match for safety

## References

- Apple Accessibility Framework: AXUIElementRef, AXParent attribute
- macOS AX Coordinate Systems: virtual vs. real positions
- uGSOT Student automation requirements