// fastpick.rs — fast native AX helper for the ugsot harness.
// Replaces per-command `osascript` spawns (slow, ~0.5s+ each) with one
// process that walks the app's AX tree via AXUIElement FFI directly.
//
// Build:  rustc -O -o .ugsot_fast fastpick.rs
//         (links ApplicationServices + CoreFoundation via #[link] below)
//
// Commands (mirror the bash harness output where practical):
//   dump [max]              COUNT n, then: role @(x,y) WxH |title|desc|value
//   brief [--problem] [--json]       text, item status, radio options and file tabs
//   nav-target [label]      unique course navigation control or To do badge
//   quiz                    AXStaticText values, one per line
//   options                 RADIO @(x,y) title='[t]' desc='[d]' value='v'
//   radios                  RADIO @(x,y) title='t' value='v'
//   strip                   Q<n> submitted|not-attempted   (strip circles)
//   find <substr>           buttons/static matching substr (read-only)
//   pick <n> [--dry]        AXPress nth AXRadioButton (1-based)
//   next|prev [--dry]       AXPress Next/Previous question button
//   goto <n> [--dry]        AXPress nth strip circle (desc suffix match)
//   gotoname <substr> [--dry]  AXPress first strip circle whose desc contains substr
//   finish [--dry]          AXPress 'Finish assessment' button
//   confirm [--dry]         AXPress exact 'Finish' first, else button containing 'Confirm'
//   back [--dry]            AXPress button with exact title/desc 'Back'
//   press <substr> [--dry]  AXPress first pressable (Button/Link/Radio/CheckBox)
//                           whose title/desc/value contains substr
//   pressn <n> <substr> [--dry]  AXPress nth pressable match (1-based)
//   pressexact <text> [--dry]    AXPress first pressable with exact title/desc
//   list <substr>           read-only: pressable matches with index (for pressn)
//   header                  one-shot page summary: key static texts + strip
//                           counts + radio count (no screenshot needed)
//   --dry / dry-run anywhere after the command = print target, do NOT press.
//
// Safety: read-only commands (dump/quiz/options/radios/strip/find) never press.
// Press commands require an explicit target match; --dry prints coords only.
// AX trust: if the terminal lacks Accessibility permission, AX calls return
// error -25211 and this tool says so instead of printing empty results.
// Renderer AX: Electron only builds the web AX tree when the app element
// reports AXEnhancedUserInterface=true (set via AXUIElementSetAttributeValue
// below on every run; without it the tree collapses to ~10 shell nodes).
// Verified live 12 Dec: setting it took dump COUNT 10 -> 573.

use std::collections::VecDeque;
use std::ffi::CString;
use std::os::raw::{c_char, c_void, c_longlong};
use std::process::Command;

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFArrayRef = *const c_void;
type CFAllocatorRef = *const c_void;
type AXUIElementRef = *const c_void;

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const AX_SUCCESS: i32 = 0;
const MAX_NODES: usize = 20000;
const MAX_DEPTH: usize = 60;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementCreateSystemWide() -> AXUIElementRef;
    fn AXUIElementGetPid(el: AXUIElementRef, pid: *mut i32) -> i32;
    fn AXUIElementCopyAttributeValue(
        el: AXUIElementRef,
        attr: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementSetAttributeValue(
        el: AXUIElementRef,
        attr: CFStringRef,
        value: CFTypeRef,
    ) -> i32;
    fn AXUIElementPerformAction(el: AXUIElementRef, action: CFStringRef) -> i32;
    fn AXValueGetValue(value: CFTypeRef, ty: i32, out: *mut c_void) -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(
        alloc: CFAllocatorRef,
        cstr: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFStringGetCString(
        s: CFStringRef,
        buf: *mut c_char,
        max_size: isize,
        encoding: u32,
    ) -> u8;
    fn CFGetTypeID(v: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFStringGetLength(s: CFStringRef) -> isize;
    fn CFBooleanGetTypeID() -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFArrayGetCount(a: CFArrayRef) -> isize;
    fn CFArrayGetValueAtIndex(a: CFArrayRef, idx: isize) -> CFTypeRef;
    fn CFNumberGetValue(num: CFTypeRef, ty: i32, out: *mut c_void) -> u8;
    fn CFRetain(v: CFTypeRef) -> CFTypeRef;
    fn CFRelease(v: CFTypeRef);
    static kCFBooleanTrue: CFTypeRef;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGPointF {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGSizeF {
    w: f64,
    h: f64,
}

fn cf_str(s: &str) -> CFStringRef {
    let c = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
    unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8) }
}

fn cf_to_string(v: CFTypeRef) -> String {
    if v.is_null() {
        return String::new();
    }
    unsafe {
        let tid = CFGetTypeID(v);
        if tid == CFStringGetTypeID() {
            // Three UTF-8 bytes per UTF-16 code unit also covers surrogate pairs.
            let capacity = CFStringGetLength(v) as usize * 3 + 1;
            let mut buf = vec![0u8; capacity];
            let ok = CFStringGetCString(
                v,
                buf.as_mut_ptr() as *mut c_char,
                buf.len() as isize,
                K_CF_STRING_ENCODING_UTF8,
            );
            if ok != 0 {
                let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                return String::from_utf8_lossy(&buf[..end]).into_owned();
            }
            String::new()
        } else if tid == CFBooleanGetTypeID() {
            if v == kCFBooleanTrue {
                "1".to_string()
            } else {
                "0".to_string()
            }
        } else if tid == CFNumberGetTypeID() {
            // kCFNumberLongLongType = 11
            let mut out: c_longlong = 0;
            if CFNumberGetValue(v, 11, &mut out as *mut _ as *mut c_void) != 0 {
                out.to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    }
}

fn copy_attr(el: AXUIElementRef, name: &str) -> (i32, CFTypeRef) {
    let attr = cf_str(name);
    let mut val: CFTypeRef = std::ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(el, attr, &mut val) };
    unsafe { CFRelease(attr) };
    (err, val)
}

fn str_attr(el: AXUIElementRef, name: &str) -> String {
    let (err, v) = copy_attr(el, name);
    if err != AX_SUCCESS || v.is_null() {
        return String::new();
    }
    let s = cf_to_string(v);
    unsafe { CFRelease(v) };
    s
}

fn point_attr(el: AXUIElementRef, name: &str) -> (f64, f64) {
    let (err, v) = copy_attr(el, name);
    if err != AX_SUCCESS || v.is_null() {
        return (0.0, 0.0);
    }
    let mut p = CGPointF::default();
    // kAXValueCGPointType = 1, kAXValueCGSizeType = 2
    let ok = unsafe { AXValueGetValue(v, 1, &mut p as *mut _ as *mut c_void) };
    unsafe { CFRelease(v) };
    if ok != 0 {
        (p.x, p.y)
    } else {
        (0.0, 0.0)
    }
}

fn size_attr(el: AXUIElementRef, name: &str) -> (f64, f64) {
    let (err, v) = copy_attr(el, name);
    if err != AX_SUCCESS || v.is_null() {
        return (0.0, 0.0);
    }
    let mut s = CGSizeF::default();
    let ok = unsafe { AXValueGetValue(v, 2, &mut s as *mut _ as *mut c_void) };
    unsafe { CFRelease(v) };
    if ok != 0 {
        (s.w, s.h)
    } else {
        (0.0, 0.0)
    }
}

// Walk up the AX tree to find real geometry from the nearest non-zero ancestor.
// Virtualized elements (e.g., list rows) report @(0,0) 0x0; their real position
// is inherited from their parent container. Returns (x, y, w, h) with any
// zero values replaced by the first non-zero ancestor's corresponding value.
fn ancestor_real_geometry(el: AXUIElementRef) -> (f64, f64, f64, f64) {
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let mut w: f64 = 0.0;
    let mut h: f64 = 0.0;
    let mut current = el;
    // Parents obtained via AXParent (+1 retained) that we own and must release
    // only when replaced or when the walk ends — never while still in use.
    let mut owned: Option<AXUIElementRef> = None;
    let mut depth = 0usize;
    const MAX_PARENT_DEPTH: usize = 50;

    while depth < MAX_PARENT_DEPTH {
        let (px, py) = point_attr(current, "AXPosition");
        let (pw, ph) = size_attr(current, "AXSize");

        if px != 0.0 { x = px; }
        if py != 0.0 { y = py; }
        if pw != 0.0 { w = pw; }
        if ph != 0.0 { h = ph; }

        // Early exit if we have all non-zero values
        if x != 0.0 && y != 0.0 && w != 0.0 && h != 0.0 {
            break;
        }

        // Get parent via AXParent
        let (err, pv) = copy_attr(current, "AXParent");
        if err != AX_SUCCESS || pv.is_null() {
            break;
        }

        // Check if parent is the same as current (root element)
        if pv == current as *const c_void {
            unsafe { CFRelease(pv); }
            break;
        }

        // AXParent returns a +1 retained AXUIElementRef. It becomes the new
        // `current`, so it must stay alive until replaced — releasing it here
        // immediately was a use-after-free (segfault on every live command).
        let parent = pv as AXUIElementRef;
        if let Some(prev) = owned.replace(parent) {
            unsafe { CFRelease(prev); }
        }
        current = parent;
        depth += 1;
    }

    // Release the last retained parent; `el` itself is owned by the caller.
    if let Some(last) = owned {
        unsafe { CFRelease(last); }
    }

    (x, y, w, h)
}

#[derive(Clone)]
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
    // Real geometry from nearest non-zero ancestor (for virtualized elements)
    real_x: f64,
    real_y: f64,
    real_w: f64,
    real_h: f64,
}

fn children_of(el: AXUIElementRef) -> Vec<AXUIElementRef> {
    let (err, v) = copy_attr(el, "AXChildren");
    if err != AX_SUCCESS || v.is_null() {
        return Vec::new();
    }
    let mut out = Vec::new();
    unsafe {
        let n = CFArrayGetCount(v as CFArrayRef);
        for i in 0..n {
            let child = CFArrayGetValueAtIndex(v as CFArrayRef, i);
            if !child.is_null() {
                let retained = CFRetain(child);
                out.push(retained as AXUIElementRef);
            }
        }
        CFRelease(v);
    }
    out
}

fn walk(root: AXUIElementRef, with_geometry: bool) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut stack: VecDeque<(AXUIElementRef, usize)> = VecDeque::new();
    // The AXEnhancedUserInterface wake-up makes the app element list
    // itself among its own AXChildren; without a visited set the walk
    // loops on the root forever (observed: COUNT 11215 all AXApplication).
    let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
    seen.insert(root as usize);
    stack.push_back((root, 0));
    while let Some((el, depth)) = stack.pop_front() {
        if nodes.len() >= MAX_NODES {
            break;
        }
        let role = str_attr(el, "AXRole");
        let title = str_attr(el, "AXTitle");
        let desc = str_attr(el, "AXDescription");
        let value = str_attr(el, "AXValue");
        let (x, y) = if with_geometry { point_attr(el, "AXPosition") } else { (0.0, 0.0) };
        let (w, h) = if with_geometry { size_attr(el, "AXSize") } else { (0.0, 0.0) };
        // A position on the screen edge is valid. Only missing dimensions
        // require extra round trips up the AX tree.
        let (rx, ry, rw, rh) = if !with_geometry || (w > 0.0 && h > 0.0) {
            (0.0, 0.0, 0.0, 0.0)
        } else {
            ancestor_real_geometry(el)
        };
        nodes.push(Node {
            el,
            role,
            title,
            desc,
            value,
            x,
            y,
            w,
            h,
            real_x: rx,
            real_y: ry,
            real_w: rw,
            real_h: rh,
        });
        if depth < MAX_DEPTH {
            let kids = children_of(el);
            // push in reverse so pop_front... we use a queue for BFS order;
            // for radio/strip indexing what matters is stable document order,
            // and BFS over this tree matches Entire Contents order closely
            // enough for index-based commands the same way the bash loop
            // (which also walks Entire Contents) behaves in practice.
            // To keep DFS pre-order (true document order), use a stack:
            // handled below by reversing into a VecDeque front-push.
            let mut rev: Vec<AXUIElementRef> = kids.into_iter().collect();
            rev.reverse();
            for k in rev {
                if seen.insert(k as usize) {
                    stack.push_front((k, depth + 1));
                }
            }
        }
    }
    nodes
}

// Electron/Chromium only exposes the renderer (web) AX tree when the app
// element has AXEnhancedUserInterface=true. Setting it on the app element
// (not the window — that errors -10006) wakes the tree up without a
// relaunch. Idempotent; safe to call on every run.
fn ensure_enhanced(app: AXUIElementRef) {
    let attr = cf_str("AXEnhancedUserInterface");
    if !attr.is_null() {
        unsafe {
            let _ = AXUIElementSetAttributeValue(app, attr, kCFBooleanTrue);
            CFRelease(attr);
        }
    }
}

// Some Electron releases expose their window to System Events but omit it
// from the app element's AXWindows/AXMainWindow attributes. If the app is
// frontmost, recover the window by walking up from the system-wide focused
// element, verifying every ancestor still belongs to the target PID.
fn focused_window_for_pid(target_pid: i32) -> Option<AXUIElementRef> {
    let system = unsafe { AXUIElementCreateSystemWide() };
    if system.is_null() {
        return None;
    }
    let (err, focused) = copy_attr(system, "AXFocusedUIElement");
    unsafe { CFRelease(system); }
    if err != AX_SUCCESS || focused.is_null() {
        return None;
    }

    let mut current = focused as AXUIElementRef;
    for _ in 0..32 {
        let mut owner_pid = 0;
        let pid_err = unsafe { AXUIElementGetPid(current, &mut owner_pid) };
        if pid_err != AX_SUCCESS || owner_pid != target_pid {
            unsafe { CFRelease(current); }
            return None;
        }
        if str_attr(current, "AXRole") == "AXWindow" {
            return Some(current);
        }
        let (parent_err, parent) = copy_attr(current, "AXParent");
        unsafe { CFRelease(current); }
        if parent_err != AX_SUCCESS || parent.is_null() {
            return None;
        }
        current = parent as AXUIElementRef;
    }
    unsafe { CFRelease(current); }
    None
}

fn press(el: AXUIElementRef) -> i32 {
    let act = cf_str("AXPress");
    let err = unsafe { AXUIElementPerformAction(el, act) };
    unsafe { CFRelease(act) };
    err
}

fn find_pid() -> Option<i32> {
    if let Ok(s) = std::env::var("UGSOT_PID") {
        if let Ok(p) = s.trim().parse::<i32>() {
            return Some(p);
        }
    }
    let out = Command::new("/usr/bin/pgrep")
        .args(["-f", "/Applications/uGSOT Student.app/Contents/MacOS/uGSOT Student"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    // The main binary line ends exactly with the app path; helpers/agent
    // lines are longer. pgrep -f only gives pids, so accept the smallest
    // pid whose cmdline matches exactly via ps.
    let mut best: Option<i32> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Ok(pid) = t.parse::<i32>() {
            if let Ok(ps) = Command::new("/bin/ps")
                .args(["-o", "command=", "-p", &pid.to_string()])
                .output()
            {
                let cmd = String::from_utf8_lossy(&ps.stdout).trim().to_string();
                if cmd == "/Applications/uGSOT Student.app/Contents/MacOS/uGSOT Student" {
                    best = Some(pid);
                    break;
                }
            }
            if best.is_none() {
                best = Some(pid);
            }
        }
    }
    best
}

fn is_strip_circle(n: &Node) -> bool {
    n.role == "AXButton"
        && (normalize_whitespace(&n.desc).ends_with(": Not attempted")
            || normalize_whitespace(&n.desc).ends_with(": Submitted"))
}

fn is_pressable(n: &Node) -> bool {
    matches!(n.role.as_str(), "AXButton" | "AXLink" | "AXRadioButton" | "AXCheckBox" | "AXMenuItem")
}

// Normalizes NBSP (U+00A0) and other whitespace variants for reliable matching.
// AppleScript can send NBSP instead of regular space, causing matches to fail.
fn normalize_whitespace(s: &str) -> String {
    s.chars().map(|c| if c == '\u{00A0}' { ' ' } else { c }).collect()
}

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

// The badge count is live and Electron sometimes inserts a non-breaking space.
fn todo_label(label: &str) -> bool {
    let mut words = label.split_whitespace();
    if words.next() != Some("To") || words.next() != Some("do") {
        return false;
    }
    match words.next() {
        None => true,
        Some(count) => count.bytes().all(|c| c.is_ascii_digit()) && words.next().is_none(),
    }
}

fn task_text<'a>(lines: &'a [&str]) -> &'a [&'a str] {
    // A partial match could hide a requirement or a Results rubric.
    if !lines.iter().any(|line| line.trim() == "Live preview") {
        return lines;
    }
    let start = lines.iter().position(|line| line.trim() == "Problem");
    let end = lines.iter().rposition(|line| {
        let text = line.trim();
        text == "Saves automatically" || text.starts_with("Saves automatically ·")
    });
    match (start, end) {
        (Some(first), Some(last)) if first + 1 < last => &lines[first..last],
        _ => lines,
    }
}

fn active_attempt(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| {
        is_strip_circle(n)
            || (n.role == "AXButton" && n.desc.ends_with(": Attempted"))
            || (n.role == "AXRadioButton" && matches_exact(n, "Attempt Close Attempt"))
            || (n.role == "AXStaticText" && n.value.starts_with("Exam in progress"))
    })
}

fn navigation_target<'a>(nodes: &'a [Node], target: Option<&str>) -> Result<Option<&'a Node>, &'static str> {
    if active_attempt(nodes) {
        return Err("active attempt detected");
    }
    let mut hits = nodes.iter().filter(|n| {
        is_pressable(n) && match target {
            Some(label) => matches_exact(n, label),
            None => [&n.title, &n.desc, &n.value].iter().any(|s| todo_label(s)),
        }
    });
    let first = hits.next();
    if hits.next().is_some() {
        return Err("ambiguous control");
    }
    Ok(first)
}

// Keep the helper buildable with rustc alone. Rust's Debug escaping uses
// \\u{...} for some characters, which is invalid in a JSON string.
fn json_string(value: &str) -> String {
    use std::fmt::Write;
    let mut result = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\u{0}'..='\u{1f}' => write!(result, "\\u{:04x}", c as u32).unwrap(),
            _ => result.push(c),
        }
    }
    result.push('"');
    result
}

fn json_strings(lines: &[&str]) -> String {
    lines.iter().map(|s| json_string(s)).collect::<Vec<_>>().join(",")
}

fn show_brief(nodes: &[Node], problem_only: bool, json: bool) {
    let text: Vec<&str> = nodes.iter()
        .filter(|n| n.role == "AXStaticText" && !n.value.is_empty())
        .map(|n| n.value.as_str()).collect();
    if text.is_empty() || (text.iter().any(|s| s.trim() == "My Courses")
        && text.last().map(|s| s.trim()) == Some("Settings")) {
        std::process::exit(4);
    }
    let lines = if problem_only { task_text(&text) } else { &text };
    let mut items = Vec::new();
    let mut controls = Vec::new();
    let mut radios = Vec::new();
    for n in nodes.iter().filter(|n| is_pressable(n)) {
        if n.role == "AXRadioButton" {
            radios.push(n);
        } else if is_strip_circle(n) || (n.role == "AXButton" && n.desc.ends_with(": Attempted")) {
            items.push(n.desc.as_str());
        } else {
            for label in [&n.title, &n.desc, &n.value] {
                if label.starts_with("Open course: ") || todo_label(label)
                    || matches!(label.as_str(), "index.html" | "styles.css" | "script.js"
                        | "Start Assessment" | "Continue Assessment"
                        | "Start after-class attempt" | "Continue after-class attempt") {
                    controls.push(label.as_str());
                    break;
                }
            }
        }
    }
    if json {
        let options = radios.iter().map(|n| format!(
            r#"{{"title":{},"description":{},"value":{}}}"#,
            json_string(&n.title), json_string(&n.desc), json_string(&n.value)
        )).collect::<Vec<_>>();
        println!(r#"{{"text":[{}],"items":[{}],"controls":[{}],"radios":[{}]}}"#,
            json_strings(lines), json_strings(&items), json_strings(&controls), options.join(","));
    } else {
        for line in lines { println!("{}", line); }
        for item in items { println!("ITEM {}", item); }
        for label in controls { println!("CONTROL {}", label); }
        for n in radios {
            println!("RADIO title={:?} description={:?} selected={:?}", n.title, n.desc, n.value);
        }
    }
}

fn center(n: &Node) -> (i64, i64) {
    // Use real geometry (from ancestor walk) when virtual geometry is zero
    // Virtualized elements report @(0,0) 0x0; their real position comes from parent
    let x = if n.x != 0.0 || n.w != 0.0 { n.x } else { n.real_x };
    let y = if n.y != 0.0 || n.h != 0.0 { n.y } else { n.real_y };
    let w = if n.w != 0.0 { n.w } else { n.real_w };
    let h = if n.h != 0.0 { n.h } else { n.real_h };
    ((x + w / 2.0) as i64, (y + h / 2.0) as i64)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: .ugsot_fast brief [--problem] [--json]|nav-target [label]|dump|quiz|options|radios|strip|find <s>|pick <n> [--dry]|next|prev|goto <n>|gotoname <s>|finish|confirm|back|press <s>|pressn <n> <s>|pressexact <s>|list [s]|header [--dry]");
        std::process::exit(2);
    }
    let dry = args.iter().any(|a| a == "--dry" || a == "dry-run" || a == "-n");
    let cmd = args[0].as_str();
    let rest: Vec<&String> = args.iter().filter(|a| !(*a == "--dry" || *a == "dry-run" || *a == "-n")).collect();
    let arg1: Option<&String> = rest.get(1).map(|v| &**v);

    let pid = match find_pid() {
        Some(p) => p,
        None => {
            eprintln!("uGSOT Student process not found");
            std::process::exit(1);
        }
    };
    let app = unsafe { AXUIElementCreateApplication(pid) };
    if app.is_null() {
        eprintln!("AXUIElementCreateApplication returned null (pid={})", pid);
        std::process::exit(1);
    }

    ensure_enhanced(app);
    // Electron can expose a small utility window before the renderer window.
    // Choose the largest live window; never walk the app element as a fallback
    // because a collapsed renderer can make its AXChildren self-referential.
    let win_el: AXUIElementRef = {
        let (err, v) = copy_attr(app, "AXWindows");
        let mut best: Option<AXUIElementRef> = None;
        let mut fallback_window: Option<AXUIElementRef> = None;
        let mut best_area = 0.0_f64;
        let mut window_count = -1_isize;
        if err == AX_SUCCESS && !v.is_null() {
            unsafe {
                let n = CFArrayGetCount(v as CFArrayRef);
                window_count = n;
                for i in 0..n {
                    let candidate = CFArrayGetValueAtIndex(v as CFArrayRef, i);
                    if candidate.is_null() {
                        continue;
                    }
                    let candidate = CFRetain(candidate) as AXUIElementRef;
                    let (width, height) = size_attr(candidate, "AXSize");
                    let area = width * height;
                    if width > 0.0 && height > 0.0 && area > best_area {
                        if let Some(previous) = best.replace(candidate) {
                            CFRelease(previous);
                        }
                        best_area = area;
                    } else if width <= 0.0 || height <= 0.0 {
                        // AXValueGetValue can fail for window geometry on some
                        // Electron builds. Retain the last window as fallback;
                        // AXWindows is normally ordered utility-first, content-last.
                        if let Some(previous) = fallback_window.replace(candidate) {
                            CFRelease(previous);
                        }
                    } else {
                        CFRelease(candidate);
                    }
                }
                CFRelease(v);
            }
        }
        if best.is_none() {
            best = fallback_window.take();
        }
        if let Some(unused) = fallback_window {
            unsafe { CFRelease(unused); }
        }
        // Some Electron builds omit AXWindows while still publishing the
        // active window through these app-level attributes.
        let mut fallback_status = String::new();
        if best.is_none() {
            for attr_name in ["AXFocusedWindow", "AXMainWindow"] {
                let (attr_err, candidate) = copy_attr(app, attr_name);
                fallback_status.push_str(&format!("{}={}; ", attr_name, attr_err));
                if attr_err != AX_SUCCESS || candidate.is_null() {
                    continue;
                }
                best = Some(candidate as AXUIElementRef);
                break;
            }
        }
        if best.is_none() {
            best = focused_window_for_pid(pid);
            if best.is_none() {
                fallback_status.push_str("AXFocusedUIElement ancestor=unavailable; ");
            }
        }
        match best {
            Some(window) => window,
            None => {
                eprintln!("NO_WINDOW: uGSOT Student (pid={}) has no accessible window (AXWindows err={}, count={}, {}). Restore the app window from the Dock and retry.", pid, err, window_count, fallback_status);
                std::process::exit(3);
            }
        }
    };

    let with_geometry = !matches!(cmd, "brief" | "quiz" | "header" | "strip");
    let mut nodes = walk(win_el, with_geometry);
    // The enhanced-UI wake-up can take a moment on a cold renderer; if the
    // tree still looks collapsed, give it one short retry before giving up.
    if nodes.len() <= 10 {
        std::thread::sleep(std::time::Duration::from_millis(900));
        ensure_enhanced(app);
        let retry = walk(win_el, with_geometry);
        if retry.len() > nodes.len() {
            nodes = retry;
        }
    }

    // AX trust / empty-tree diagnostic on any command.
    if nodes.len() <= 1 {
        eprintln!(
            "WARNING: AX tree has {} node(s) — renderer AX may be collapsed, or Accessibility permission is missing (AXError -25211 = not trusted).",
            nodes.len()
        );
    }

    let do_press = |n: &Node, label: &str| -> ! {
        let (cx, cy) = center(n);
        if dry {
            println!(
                "DRY would press {} {} @({},{}) role={} title='{}' desc='{}'",
                label, n.role, cx, cy, n.role, n.title, n.desc
            );
            std::process::exit(0);
        }
        let err = press(n.el);
        if err == AX_SUCCESS {
            println!("pressed {} @({},{})", label, cx, cy);
        } else {
            println!("AXPress failed err={} for {} @({},{})", err, label, cx, cy);
            std::process::exit(1);
        }
        std::process::exit(0);
    };

    match cmd {
        "brief" => show_brief(&nodes, args.iter().any(|s| s == "--problem"), args.iter().any(|s| s == "--json")),
        "nav-target" => {
            // Private to open-todo. Exit 4 only when no action was attempted,
            // so a slow page can be polled without double-pressing a control.
            let target = arg1.map(String::as_str);
            let label = target.unwrap_or("To do");
            match navigation_target(&nodes, target) {
                Ok(Some(node)) => do_press(node, label),
                Ok(None) => std::process::exit(4),
                Err(reason) => {
                    eprintln!("open-todo: {} ({})", reason, label);
                    std::process::exit(1);
                }
            }
        }
        "dump" => {
            let max: usize = arg1
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(MAX_NODES);
            println!("COUNT {}", nodes.len());
            for n in nodes.iter().take(max) {
                println!(
                    "{} @({},{}) {}x{} |{}|{}|{}|",
                    n.role,
                    n.x as i64,
                    n.y as i64,
                    n.w as i64,
                    n.h as i64,
                    n.title,
                    n.desc,
                    n.value
                );
            }
        }
        "quiz" => {
            for n in &nodes {
                if n.role == "AXStaticText" && !n.value.is_empty() {
                    println!("{}", n.value);
                }
            }
        }
        "options" => {
            for n in &nodes {
                if n.role == "AXRadioButton" {
                    println!(
                        "RADIO @({},{}) title='[{}]' desc='[{}]' value='{}'",
                        n.x as i64, n.y as i64, n.title, n.desc, n.value
                    );
                }
            }
        }
        "radios" => {
            for n in &nodes {
                if n.role == "AXRadioButton" {
                    println!(
                        "RADIO @({},{}) title='{}' value='{}'",
                        n.x as i64, n.y as i64, n.title, n.value
                    );
                }
            }
        }
        "strip" => {
            let mut idx = 0;
            for n in &nodes {
                if is_strip_circle(n) {
                    idx += 1;
                    let desc_norm = normalize_whitespace(&n.desc);
                    let st = if desc_norm.ends_with(": Submitted") {
                        "submitted"
                    } else {
                        "not-attempted"
                    };
                    println!("Q{} {}", idx, st);
                }
            }
        }
        "find" => {
            let needle = arg1.map(|s| s.as_str()).unwrap_or("");
            if needle.is_empty() {
                eprintln!("usage: .ugsot_fast find <substr>");
                std::process::exit(2);
            }
            for n in &nodes {
                if matches_contains(n, needle) {
                    let (cx, cy) = center(n);
                    println!(
                        "{} @({},{}) center=({},{}) title='{}' desc='{}' value='{}'",
                        n.role, n.x as i64, n.y as i64, cx, cy, n.title, n.desc, n.value
                    );
                }
            }
        }
        "pick" => {
            let target: usize = match arg1.and_then(|s| s.parse::<usize>().ok()) {
                Some(v) if (1..=8).contains(&v) => v,
                _ => {
                    eprintln!("usage: .ugsot_fast pick <1-4> [--dry]");
                    std::process::exit(2);
                }
            };
            // Prefer on-screen radios (w/h > 0): sidebar/tab radios are
            // 0x0 ghosts that would offset the 1-based option index.
            // Use real geometry (from ancestor walk) when virtual geometry is zero.
            let on_screen: Vec<&Node> = nodes.iter().filter(|n| {
                n.role == "AXRadioButton"
                    && (n.w > 0.0 && n.h > 0.0 || n.real_w > 0.0 && n.real_h > 0.0)
            }).collect();
            let mut idx = 0usize;
            let mut found: Option<&Node> = None;
            if !on_screen.is_empty() {
                if let Some(n) = on_screen.get(target - 1) { found = Some(n); }
            } else {
                for n in &nodes {
                    if n.role == "AXRadioButton" {
                        idx += 1;
                        if idx == target { found = Some(n); break; }
                    }
                }
            }
            match found {
                Some(n) => {
                    let (cx, cy) = center(n);
                    if dry {
                        println!(
                            "DRY would pick radio {} @({},{}) title='{}' desc='{}' value='{}'",
                            target, cx, cy, n.title, n.desc, n.value
                        );
                    } else {
                        let err = press(n.el);
                        if err == AX_SUCCESS {
                            println!("picked radio @({},{})", cx, cy);
                        } else {
                            println!("radio {} AXPress failed err={}", target, err);
                            std::process::exit(1);
                        }
                    }
                }
                None => println!("radio {} not found", target),
            }
        }
        "next" | "prev" => {
            let needle = if cmd == "next" {
                "Next question"
            } else {
                "Previous question"
            };
            match nodes.iter().find(|n| {
                n.role == "AXButton"
                    && (n.title.contains(needle) || n.desc.contains(needle))
            }) {
                Some(n) => do_press(n, needle),
                None => println!("no {} button found", cmd),
            }
        }
        "goto" => {
            let target: usize = match arg1.and_then(|s| s.parse::<usize>().ok()) {
                Some(v) if v >= 1 => v,
                _ => {
                    eprintln!("usage: .ugsot_fast goto <n> [--dry]");
                    std::process::exit(2);
                }
            };
            let mut idx = 0usize;
            let mut found: Option<&Node> = None;
            for n in &nodes {
                if is_strip_circle(n) {
                    idx += 1;
                    if idx == target {
                        found = Some(n);
                        break;
                    }
                }
            }
            match found {
                Some(n) => do_press(n, &format!("circle Q{}", target)),
                None => println!("circle {} not found (count={})", target, idx),
            }
        }
        "gotoname" => {
            let needle = arg1.map(|s| s.as_str()).unwrap_or("");
            if needle.is_empty() {
                eprintln!("usage: .ugsot_fast gotoname <substr> [--dry]");
                std::process::exit(2);
            }
            match nodes.iter().find(|n| n.role == "AXButton" && n.desc.contains(needle)) {
                Some(n) => do_press(n, &format!("gotoname '{}'", needle)),
                None => println!("circle containing '{}' not found", needle),
            }
        }
        "finish" => {
            match nodes.iter().find(|n| {
                n.role == "AXButton"
                    && (n.title.contains("Finish assessment")
                        || n.desc.contains("Finish assessment"))
            }) {
                Some(n) => do_press(n, "Finish assessment"),
                None => println!("no Finish assessment button found"),
            }
        }
        "confirm" => {
            // Exact 'Finish' first (dialog button), then any 'Confirm'.
            // 'Finish assessment' matches neither, so this cannot finish
            // the whole assessment from the wrong screen.
            let exact = nodes
                .iter()
                .find(|n| n.role == "AXButton" && (n.title == "Finish" || n.desc == "Finish"));
            let conf = nodes.iter().find(|n| {
                n.role == "AXButton" && (n.title.contains("Confirm") || n.desc.contains("Confirm"))
            });
            match exact.or(conf) {
                Some(n) => do_press(n, "Confirm/Finish"),
                None => println!("no Confirm button found"),
            }
        }
                "back" => {
            let exact = nodes.iter().find(|n| n.role == "AXButton" && (n.title == "Back" || n.desc == "Back"));
            let starts = nodes.iter().find(|n| n.role == "AXButton" && (n.title.starts_with("Back") || n.desc.starts_with("Back")));
            match exact.or(starts) {
                Some(n) => do_press(n, "Back"),
                None => println!("no Back button found"),
            }
        }
        "press" | "pressn" | "pressexact" => {
            let (want_n, needle): (usize, String) = if cmd == "pressn" {
                let n: usize = match arg1.and_then(|s| s.parse::<usize>().ok()) {
                    Some(v) if v >= 1 => v,
                    _ => { eprintln!("usage: .ugsot_fast pressn <n> <substr>"); std::process::exit(2); }
                };
                let text = rest.iter().skip(2).map(|s| s.as_str()).collect::<Vec<_>>().join(" ");
                if text.is_empty() { eprintln!("usage: .ugsot_fast pressn <n> <substr>"); std::process::exit(2); }
                (n, text)
            } else {
                let text = rest.iter().skip(1).map(|s| s.as_str()).collect::<Vec<_>>().join(" ");
                if text.is_empty() { eprintln!("usage: .ugsot_fast {} <substr>", cmd); std::process::exit(2); }
                (1usize, text)
            };
            let mut hits: Vec<&Node> = Vec::new();
            for n in &nodes {
                if !is_pressable(n) { continue; }
                let hit = if cmd == "pressexact" { matches_exact(n, &needle) } else { matches_contains(n, &needle) };
                if hit { hits.push(n); }
            }
            if hits.len() < want_n {
                println!("press target '{}' #{} not found (matches={})", needle, want_n, hits.len());
            } else {
                let n = hits[want_n - 1];
                do_press(n, &format!("{} '{}' #{}", cmd, needle, want_n));
            }
        }
        "list" => {
            let needle = rest.iter().skip(1).map(|s| s.as_str()).collect::<Vec<_>>().join(" ");
            let mut idx = 0usize;
            for n in &nodes {
                if is_pressable(n) && (needle.is_empty() || matches_contains(n, &needle)) {
                    idx += 1;
                    let (cx, cy) = center(n);
                    println!("#{idx} {} @({cx},{cy}) {}x{} title='{}' desc='{}' value='{}'", n.role, n.w as i64, n.h as i64, n.title, n.desc, n.value);
                }
            }
            if idx == 0 { println!("no pressable matches"); }
        }
        "header" => {
            let keys = ["Post-class", "Pre-class", "assessment", "ASSESSMENT", "QUESTION", "PRACTICE", "Answer saved", "Score", "Passed", "questions answered", "All caught up", "Nothing to submit", "to submit", "Submit", "best", "Lecture", "lecture"];
            for n in &nodes {
                if n.role == "AXStaticText" && !n.value.is_empty() && keys.iter().any(|k| n.value.contains(k)) {
                    println!("{}", n.value);
                }
            }
            let mut sub = 0usize; let mut tot = 0usize;
            for n in &nodes {
                if is_strip_circle(n) {
                    tot += 1;
                    if normalize_whitespace(&n.desc).ends_with(": Submitted") { sub += 1; }
                }
            }
            let radios = nodes.iter().filter(|n| n.role == "AXRadioButton").count();
            println!("STRIP submitted={} total={} radios={} nodes={}", sub, tot, radios, nodes.len());
        }
        _ => {
            eprintln!("unknown command '{}'", cmd);
            std::process::exit(2);
        }
    }
}
