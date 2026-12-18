// Native uGSOT Student CLI. Build with ./build.sh on macOS.
mod choices;
mod cli;
mod desktop;
mod diagrams;
mod question;

use std::collections::HashSet;
use std::ffi::CString;
use std::os::raw::{c_char, c_longlong, c_void};
use std::process::Command;
use std::time::Duration;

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
    fn AXUIElementCopyMultipleAttributeValues(
        el: AXUIElementRef,
        attributes: CFArrayRef,
        options: u32,
        values: *mut CFArrayRef,
    ) -> i32;
    fn AXUIElementSetAttributeValue(el: AXUIElementRef, attr: CFStringRef, value: CFTypeRef)
        -> i32;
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
    fn CFStringGetCString(s: CFStringRef, buf: *mut c_char, max_size: isize, encoding: u32) -> u8;
    fn CFGetTypeID(v: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFStringGetLength(s: CFStringRef) -> isize;
    fn CFBooleanGetTypeID() -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFArrayCreate(
        alloc: CFAllocatorRef,
        values: *const CFTypeRef,
        count: isize,
        callbacks: CFTypeRef,
    ) -> CFArrayRef;
    fn CFArrayGetTypeID() -> usize;
    fn CFArrayGetCount(a: CFArrayRef) -> isize;
    fn CFArrayGetValueAtIndex(a: CFArrayRef, idx: isize) -> CFTypeRef;
    fn CFNumberGetValue(num: CFTypeRef, ty: i32, out: *mut c_void) -> u8;
    fn CFRetain(v: CFTypeRef) -> CFTypeRef;
    fn CFRelease(v: CFTypeRef);
    static kCFBooleanTrue: CFTypeRef;
    static kCFBooleanFalse: CFTypeRef;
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

        if px != 0.0 {
            x = px;
        }
        if py != 0.0 {
            y = py;
        }
        if pw != 0.0 {
            w = pw;
        }
        if ph != 0.0 {
            h = ph;
        }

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
            unsafe {
                CFRelease(pv);
            }
            break;
        }

        // AXParent returns a +1 retained AXUIElementRef. It becomes the new
        // `current`, so it must stay alive until replaced — releasing it here
        // immediately was a use-after-free (segfault on every live command).
        let parent = pv as AXUIElementRef;
        if let Some(prev) = owned.replace(parent) {
            unsafe {
                CFRelease(prev);
            }
        }
        current = parent;
        depth += 1;
    }

    // Release the last retained parent; `el` itself is owned by the caller.
    if let Some(last) = owned {
        unsafe {
            CFRelease(last);
        }
    }

    (x, y, w, h)
}

#[derive(Default)]
struct Node {
    el: AXUIElementRef,
    depth: usize,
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

// Each queued child is retained independently of its parent array. Nodes
// own that retain until the caller finishes using the snapshot.
impl Drop for Node {
    fn drop(&mut self) {
        if !self.el.is_null() {
            unsafe { CFRelease(self.el) };
        }
    }
}

struct Attributes {
    keys: [CFStringRef; 5],
    array: CFArrayRef,
}

impl Attributes {
    fn new() -> Self {
        let keys = [
            "AXRole",
            "AXTitle",
            "AXDescription",
            "AXValue",
            "AXChildren",
        ]
        .map(cf_str);
        // No callbacks: the array borrows the CFStrings owned by this struct.
        let array = unsafe {
            CFArrayCreate(
                std::ptr::null(),
                keys.as_ptr(),
                keys.len() as isize,
                std::ptr::null(),
            )
        };
        Self { keys, array }
    }

    fn read(&self, el: AXUIElementRef) -> ([String; 4], Vec<AXUIElementRef>) {
        let mut values = std::ptr::null();
        let err = unsafe { AXUIElementCopyMultipleAttributeValues(el, self.array, 0, &mut values) };
        if err == AX_SUCCESS && !values.is_null() {
            unsafe {
                if CFArrayGetCount(values) == self.keys.len() as isize {
                    let field = |i| CFArrayGetValueAtIndex(values, i);
                    let text = [0, 1, 2, 3].map(|i| cf_to_string(field(i)));
                    let children = retained_children(field(4));
                    CFRelease(values);
                    return (text, children);
                }
                CFRelease(values);
            }
        }
        // Some native controls implement only the single-attribute API.
        let text = ["AXRole", "AXTitle", "AXDescription", "AXValue"].map(|key| str_attr(el, key));
        let (_, array) = copy_attr(el, "AXChildren");
        let children = retained_children(array);
        if !array.is_null() {
            unsafe {
                CFRelease(array);
            }
        }
        (text, children)
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe {
            CFRelease(self.array);
            for key in self.keys {
                CFRelease(key);
            }
        }
    }
}

fn retained_children(array: CFArrayRef) -> Vec<AXUIElementRef> {
    // Missing attributes in a batch can be CFNull or AXValue errors.
    if array.is_null() || unsafe { CFGetTypeID(array) != CFArrayGetTypeID() } {
        return Vec::new();
    }
    unsafe {
        (0..CFArrayGetCount(array))
            .filter_map(|i| {
                let child = CFArrayGetValueAtIndex(array, i);
                if child.is_null() {
                    None
                } else {
                    Some(CFRetain(child))
                }
            })
            .collect()
    }
}

fn walk(root: AXUIElementRef, with_geometry: bool) -> Vec<Node> {
    let attrs = Attributes::new();
    let mut nodes = Vec::new();
    let mut seen = HashSet::from([root]);
    let mut stack = vec![(unsafe { CFRetain(root) }, 0)];
    while let Some((el, depth)) = stack.pop() {
        if nodes.len() >= MAX_NODES {
            unsafe { CFRelease(el) };
            continue;
        }
        let ([role, title, desc, value], children) = attrs.read(el);
        let (x, y) = if with_geometry {
            point_attr(el, "AXPosition")
        } else {
            (0.0, 0.0)
        };
        let (w, h) = if with_geometry {
            size_attr(el, "AXSize")
        } else {
            (0.0, 0.0)
        };
        let (real_x, real_y, real_w, real_h) = if with_geometry && (w == 0.0 || h == 0.0) {
            ancestor_real_geometry(el)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        nodes.push(Node {
            el,
            depth,
            role,
            title,
            desc,
            value,
            x,
            y,
            w,
            h,
            real_x,
            real_y,
            real_w,
            real_h,
        });
        // Reverse push preserves document order. Electron can point back
        // to the root, so release duplicate retains before continuing.
        for child in children.into_iter().rev() {
            if depth < MAX_DEPTH && seen.insert(child) {
                stack.push((child, depth + 1));
            } else {
                unsafe { CFRelease(child) };
            }
        }
    }
    nodes
}

// Electron/Chromium only exposes the renderer (web) AX tree when the app
// element has AXEnhancedUserInterface=true. Setting it on the app element
// (not the window — that errors -10006) wakes the tree up without a
// relaunch. Idempotent; safe to call on every run.
fn enhanced(app: AXUIElementRef, enabled: bool) {
    let attr = cf_str("AXEnhancedUserInterface");
    if !attr.is_null() {
        unsafe {
            let _ = AXUIElementSetAttributeValue(
                app,
                attr,
                if enabled {
                    kCFBooleanTrue
                } else {
                    kCFBooleanFalse
                },
            );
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
    unsafe {
        CFRelease(system);
    }
    if err != AX_SUCCESS || focused.is_null() {
        return None;
    }

    let mut current = focused as AXUIElementRef;
    for _ in 0..32 {
        let mut owner_pid = 0;
        let pid_err = unsafe { AXUIElementGetPid(current, &mut owner_pid) };
        if pid_err != AX_SUCCESS || owner_pid != target_pid {
            unsafe {
                CFRelease(current);
            }
            return None;
        }
        if str_attr(current, "AXRole") == "AXWindow" {
            return Some(current);
        }
        let (parent_err, parent) = copy_attr(current, "AXParent");
        unsafe {
            CFRelease(current);
        }
        if parent_err != AX_SUCCESS || parent.is_null() {
            return None;
        }
        current = parent as AXUIElementRef;
    }
    unsafe {
        CFRelease(current);
    }
    None
}

fn press(el: AXUIElementRef) -> i32 {
    let act = cf_str("AXPress");
    let err = unsafe { AXUIElementPerformAction(el, act) };
    unsafe { CFRelease(act) };
    err
}

const STUDENT: &str = "/Applications/uGSOT Student.app/Contents/MacOS/uGSOT Student";
const EXAM: &str = "/Applications/upGrad SOT Exam.app/Contents/MacOS/upGrad SOT Exam";

fn process_id(lines: &str, executable: &str, requested: Option<i32>) -> Option<i32> {
    lines.lines().find_map(|line| {
        let (pid, path) = line.trim().split_once(char::is_whitespace)?;
        let pid = pid.parse::<i32>().ok()?;
        (path.trim_start() == executable && requested.is_none_or(|p| p == pid)).then_some(pid)
    })
}

fn find_pid(executable: &str) -> Result<Option<i32>, String> {
    let requested = if executable == STUDENT {
        std::env::var("UGSOT_PID")
            .ok()
            .map(|s| s.trim().parse::<i32>())
            .transpose()
            .map_err(|_| "invalid UGSOT_PID")?
    } else {
        None
    };
    let ps = Command::new("/bin/ps")
        .args(["-axo", "pid=,comm="])
        .output()
        .map_err(|e| e.to_string())?;
    if !ps.status.success() {
        return Err("could not list running applications".into());
    }
    Ok(process_id(
        &String::from_utf8_lossy(&ps.stdout),
        executable,
        requested,
    ))
}

fn is_strip_circle(n: &Node) -> bool {
    n.role == "AXButton" && strip_status(&n.desc).is_some()
}

fn strip_status(desc: &str) -> Option<&'static str> {
    match desc.rsplit_once(':')?.1.trim() {
        "Not attempted" => Some("not-attempted"),
        "Attempted" => Some("attempted"),
        "Submitted" => Some("submitted"),
        _ => None,
    }
}

fn is_pressable(n: &Node) -> bool {
    matches!(
        n.role.as_str(),
        "AXButton" | "AXLink" | "AXRadioButton" | "AXCheckBox" | "AXMenuItem"
    )
}

// Normalizes NBSP (U+00A0) and other whitespace variants for reliable matching.
// AppleScript can send NBSP instead of regular space, causing matches to fail.
fn normalize_whitespace(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains('\u{00A0}') {
        s.replace('\u{00A0}', " ").into()
    } else {
        s.into()
    }
}

fn matches_contains(n: &Node, needle: &str) -> bool {
    let needle_norm = normalize_whitespace(needle);
    normalize_whitespace(&n.title).contains(needle_norm.as_ref())
        || normalize_whitespace(&n.desc).contains(needle_norm.as_ref())
        || normalize_whitespace(&n.value).contains(needle_norm.as_ref())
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
            || (n.role == "AXRadioButton" && matches_exact(n, "Attempt Close Attempt"))
            || (n.role == "AXStaticText" && n.value.starts_with("Exam in progress"))
    })
}

fn navigation_target<'a>(
    nodes: &'a [Node],
    target: Option<&str>,
) -> Result<Option<&'a Node>, &'static str> {
    if active_attempt(nodes) {
        return Err("active attempt detected");
    }
    let mut hits = nodes.iter().filter(|n| {
        is_pressable(n)
            && match target {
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
    lines
        .iter()
        .map(|s| json_string(s))
        .collect::<Vec<_>>()
        .join(",")
}

fn show_brief(nodes: &[Node], problem_only: bool, json: bool) {
    let text: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == "AXStaticText" && !n.value.is_empty())
        .map(|n| n.value.as_str())
        .collect();
    if text.is_empty()
        || (text.iter().any(|s| s.trim() == "My Courses")
            && text.last().map(|s| s.trim()) == Some("Settings"))
    {
        eprintln!("brief: page content unavailable after refresh");
        std::process::exit(4);
    }
    let lines = if problem_only {
        task_text(&text)
    } else {
        &text
    };
    let mut items = Vec::new();
    let mut controls = Vec::new();
    let radios = cli::radios(nodes);
    for n in nodes
        .iter()
        .filter(|n| is_pressable(n) && n.role != "AXRadioButton")
    {
        if is_strip_circle(n) {
            items.push(n.desc.as_str());
        } else {
            for label in [&n.title, &n.desc, &n.value] {
                if label.starts_with("Open course: ")
                    || todo_label(label)
                    || matches!(
                        label.as_str(),
                        "index.html"
                            | "styles.css"
                            | "script.js"
                            | "Start Assessment"
                            | "Continue Assessment"
                            | "Start after-class attempt"
                            | "Continue after-class attempt"
                    )
                {
                    controls.push(label.as_str());
                    break;
                }
            }
        }
    }
    if json {
        let options = radios
            .iter()
            .map(|n| {
                format!(
                    r#"{{"title":{},"description":{},"value":{}}}"#,
                    json_string(&n.title),
                    json_string(&n.desc),
                    json_string(&n.value)
                )
            })
            .collect::<Vec<_>>();
        println!(
            r#"{{"text":[{}],"items":[{}],"controls":[{}],"radios":[{}]}}"#,
            json_strings(lines),
            json_strings(&items),
            json_strings(&controls),
            options.join(",")
        );
    } else {
        for line in lines {
            println!("{}", line);
        }
        for item in items {
            println!("ITEM {}", item);
        }
        for label in controls {
            println!("CONTROL {}", label);
        }
        for n in radios {
            println!(
                "RADIO title={:?} description={:?} selected={:?}",
                n.title, n.desc, n.value
            );
        }
    }
}

fn center(n: &Node) -> (i64, i64) {
    // Use real geometry (from ancestor walk) when virtual geometry is zero
    // Virtualized elements report @(0,0) 0x0; their real position comes from parent
    let x = if n.x != 0.0 || n.w != 0.0 {
        n.x
    } else {
        n.real_x
    };
    let y = if n.y != 0.0 || n.h != 0.0 {
        n.y
    } else {
        n.real_y
    };
    let w = if n.w != 0.0 { n.w } else { n.real_w };
    let h = if n.h != 0.0 { n.h } else { n.real_h };
    ((x + w / 2.0) as i64, (y + h / 2.0) as i64)
}

struct Student {
    app: AXUIElementRef,
    window: AXUIElementRef,
}

impl Drop for Student {
    fn drop(&mut self) {
        unsafe {
            CFRelease(self.window);
            CFRelease(self.app);
        }
    }
}

impl Student {
    fn connect(wait_for_launch: bool) -> Result<Self, String> {
        let pid = find_pid(STUDENT)?.ok_or("uGSOT Student process not found")?;
        let app = unsafe { AXUIElementCreateApplication(pid) };
        if app.is_null() {
            return Err("cannot access uGSOT Student".into());
        }
        enhanced(app, true);
        let delays: &[u64] = if wait_for_launch {
            &[0, 100, 200, 400, 800, 1200]
        } else {
            &[0]
        };
        for &delay in delays {
            std::thread::sleep(Duration::from_millis(delay));
            if let Some(window) = Self::window(app, pid) {
                return Ok(Self { app, window });
            }
        }
        unsafe {
            CFRelease(app);
        }
        Err(format!("NO_WINDOW: uGSOT Student (pid={pid}) has no accessible window. Check Accessibility access and restore the window from the Dock."))
    }

    fn window(app: AXUIElementRef, pid: i32) -> Option<AXUIElementRef> {
        // The first entry can be a small utility panel. Use the largest
        // window and keep the last one if all bounds are unavailable.
        let (_, array) = copy_attr(app, "AXWindows");
        if !array.is_null() {
            let windows = retained_children(array);
            unsafe {
                CFRelease(array);
            }
            let best = windows.iter().copied().max_by_key(|&el| {
                let (w, h) = size_attr(el, "AXSize");
                (w * h) as u64
            });
            if let Some(window) = best {
                unsafe {
                    CFRetain(window);
                }
                for el in windows {
                    unsafe {
                        CFRelease(el);
                    }
                }
                return Some(window);
            }
        }
        for name in ["AXFocusedWindow", "AXMainWindow"] {
            let (err, window) = copy_attr(app, name);
            if err == AX_SUCCESS && !window.is_null() {
                return Some(window);
            }
        }
        focused_window_for_pid(pid)
    }

    fn refresh(&self) {
        enhanced(self.app, false);
        enhanced(self.app, true);
        std::thread::sleep(Duration::from_millis(200));
    }

    fn snapshot(&self, with_geometry: bool) -> Vec<Node> {
        let nodes = walk(self.window, with_geometry);
        let sidebar = nodes
            .iter()
            .filter(|n| n.role == "AXStaticText")
            .next_back()
            .is_some_and(|n| n.value.trim() == "Settings")
            && nodes.iter().any(|n| n.value == "My Courses");
        if nodes.len() > 10 && !sidebar {
            return nodes;
        }
        self.refresh();
        for delay in [0, 200, 500] {
            std::thread::sleep(Duration::from_millis(delay));
            let retry = walk(self.window, with_geometry);
            if retry.len() > 10 && (!sidebar || retry.len() > nodes.len()) {
                return retry;
            }
        }
        nodes
    }
}

fn main() {
    if let Err(message) = cli::run(std::env::args().skip(1).collect()) {
        eprintln!("ugsot: {}", message);
        std::process::exit(if message.starts_with("NO_WINDOW:") {
            3
        } else {
            1
        });
    }
}
