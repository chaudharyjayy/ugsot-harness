// Platform operations for the foreground Student window. Exam status is
// deliberately independent of the Student window and its action dispatcher.
use super::*;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

fn root() -> Result<PathBuf> {
    let mut path = std::env::current_exe().map_err(|e| e.to_string())?;
    path.pop();
    Ok(path)
}

fn checked(command: &mut Command) -> Result<String> {
    let output = command.output().map_err(|err| err.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{}: {}",
            command.get_program().to_string_lossy(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

pub(super) fn state() -> Result<()> {
    match std::fs::read_to_string(root()?.join("session.json")) {
        Ok(s) => print!("{s}"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => println!("{{}}"),
        Err(e) => return Err(e.to_string()),
    }
    Ok(())
}

pub(super) fn exam_status(json: bool) -> Result<()> {
    let status = if let Some(pid) = find_pid(EXAM)? {
        let app = unsafe { AXUIElementCreateApplication(pid) };
        if app.is_null() {
            return Err("Exam application unavailable".into());
        }
        let front = str_attr(app, "AXFrontmost");
        unsafe {
            CFRelease(app);
        }
        match front.as_str() {
            "1" => "foreground",
            "0" => "background",
            _ => "unavailable",
        }
    } else {
        "closed"
    };
    if json {
        println!(r#"{{"app":"upGrad SOT Exam","status":"{status}"}}"#);
    } else {
        println!("upGrad SOT Exam: {status}");
    }
    Ok(())
}

pub(super) fn require_front(student: &Student) -> Result<()> {
    if str_attr(student.app, "AXFrontmost") != "1" {
        return Err("bring uGSOT Student to the front first (./ugsot focus)".into());
    }
    Ok(())
}

pub(super) fn activate() -> Result<()> {
    checked(
        Command::new("/usr/bin/osascript")
            .args(["-e", r#"tell application "uGSOT Student" to activate"#]),
    )?;
    Ok(())
}

fn rect(student: &Student) -> Result<(i64, i64, i64, i64)> {
    let (x, y) = point_attr(student.window, "AXPosition");
    let (w, h) = size_attr(student.window, "AXSize");
    if w < 1.0 || h < 1.0 {
        return Err("Student window has no usable bounds".into());
    }
    Ok((x as i64, y as i64, w as i64, h as i64))
}

pub(super) fn bounds(student: &Student) -> Result<String> {
    let (x, y, w, h) = rect(student)?;
    Ok(format!("window @({x},{y}) {w}x{h}"))
}

fn capture(student: &Student, path: &Path) -> Result<()> {
    require_front(student)?;
    let (x, y, w, h) = rect(student)?;
    checked(
        Command::new("/usr/sbin/screencapture")
            .arg("-x")
            .arg(format!("-R{x},{y},{w},{h}"))
            .arg(path),
    )?;
    Ok(())
}

pub(super) fn shot(student: &Student, path: Option<&str>) -> Result<()> {
    let path = Path::new(path.unwrap_or("/tmp/ugsot-shot.png"));
    let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
    capture(student, &absolute)?;
    println!("saved {} ({})", path.display(), bounds(student)?);
    Ok(())
}

pub(super) fn scroll(student: &Student, lines: &str) -> Result<()> {
    let lines: i32 = lines.parse().map_err(|_| "invalid scroll distance")?;
    let (x, y, w, h) = rect(student)?;
    require_front(student)?;
    let script = format!(
        r#"
        ObjC.import('CoreGraphics');
        const source = $.CGEventSourceCreate(1);
        const point = {{x:{}, y:{}}};
        $.CGEventPost(0, $.CGEventCreateMouseEvent(source, 5, point, 0));
        $.CGEventPost(0, $.CGEventCreateScrollWheelEvent(source, $.kCGScrollEventUnitLine, 2, {lines}, 0));
    "#,
        x + w / 2,
        y + h / 2
    );
    checked(Command::new("/usr/bin/osascript").args(["-l", "JavaScript", "-e", &script]))?;
    println!("scrolled {lines} lines");
    Ok(())
}

fn source(path: &str) -> Result<PathBuf> {
    let file = std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(format!("expected a nonempty source file: {path}"));
    }
    std::fs::read_to_string(&file).map_err(|e| format!("{path}: {e}"))?;
    Ok(file)
}

fn paste(path: &Path, code: bool) -> Result<()> {
    let mut cmd = Command::new("/usr/bin/osascript");
    cmd.arg(root()?.join("tools/webpaste.applescript"))
        .arg(path);
    if code {
        cmd.arg("--code");
    }
    println!("{}", checked(&mut cmd)?);
    Ok(())
}

pub(super) fn webpaste(path: &str) -> Result<()> {
    if path == "--check" {
        return paste(Path::new(path), false);
    }
    paste(&source(path)?, false)
}

fn focus_editor(student: &Student, code: bool) -> Result<()> {
    let nodes = student.snapshot(false);
    let mut editors = nodes
        .iter()
        .filter(|n| n.role == "AXTextArea" && (code || n.desc.starts_with("Editor content")));
    let editor = editors.next().ok_or("no accessible editor on this page")?;
    if editors.next().is_some() {
        return Err("more than one editor is visible".into());
    }
    require_front(student)?;
    let attr = cf_str("AXFocused");
    let err = unsafe { AXUIElementSetAttributeValue(editor.el, attr, kCFBooleanTrue) };
    unsafe {
        CFRelease(attr);
    }
    if err != AX_SUCCESS && str_attr(editor.el, "AXFocused") != "1" {
        return Err("click inside the intended editor and try again".into());
    }
    Ok(())
}

pub(super) fn paste_files(student: &Student, cmd: &str, paths: &[&str]) -> Result<()> {
    // Validate every source before modifying either editor.
    let files = paths
        .iter()
        .map(|p| source(p))
        .collect::<Result<Vec<_>>>()?;
    let code = cmd == "code";
    require_front(student)?;
    for (i, file) in files.iter().enumerate() {
        if !code {
            let tab = ["index.html", "styles.css"][i];
            let nodes = student.snapshot(false);
            let mut matches = nodes
                .iter()
                .filter(|n| is_pressable(n) && matches_exact(n, tab));
            if let Some(n) = matches.next() {
                if matches.next().is_some() {
                    return Err(format!("ambiguous tab: {tab}"));
                }
                require_front(student)?;
                if press(n.el) != AX_SUCCESS {
                    return Err(format!("could not select {tab}"));
                }
                std::thread::sleep(Duration::from_millis(150));
                if str_attr(n.el, "AXSelected") == "0" {
                    return Err(format!("{tab} did not activate"));
                }
            } else if cmd == "web" {
                return Err(format!("missing file tab: {tab}"));
            }
        }
        focus_editor(student, code)?;
        paste(file, code)?;
    }
    Ok(())
}

// OCR is only used for the existing Student Homework Start/Continue fallback.
fn first_start_line(ocr: &str) -> Option<(f64, f64)> {
    ocr.lines()
        .filter_map(|line| {
            let (box_text, label) = line.split_once('\t')?;
            if !matches!(label.split_whitespace().next(), Some("Start" | "Continue")) {
                return None;
            }
            let mut fields = box_text.split(',').map(|v| v.parse::<u32>().ok());
            let (x, y, w, h) = (
                fields.next()??,
                fields.next()??,
                fields.next()??,
                fields.next()??,
            );
            Some((x as f64 + w as f64 / 2.0, y as f64 + h as f64 / 2.0))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

pub(super) fn start_from_ocr(student: &Student, dry: bool) -> Result<()> {
    require_front(student)?;
    let original = rect(student)?;
    let path = PathBuf::from(checked(
        Command::new("/usr/bin/mktemp").arg("-t").arg("ugsot-start"),
    )?);
    let result = capture(student, &path).and_then(|()| {
        let png = std::fs::read(&path).map_err(|e| e.to_string())?;
        if png.len() < 24 || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("invalid screenshot format".into());
        }
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        let ocr = checked(Command::new(root()?.join(".ocr_bin")).arg(&path))?;
        let (px, py) = first_start_line(&ocr).ok_or("no Start or Continue control")?;
        if px >= width as f64 || py >= height as f64 {
            return Err("invalid OCR bounds".into());
        }
        let (x, y, w, h) = original;
        Ok((
            x + (px * w as f64 / width as f64) as i64,
            y + (py * h as f64 / height as f64) as i64,
        ))
    });
    let _ = std::fs::remove_file(&path);
    let (x, y) = result?;
    if dry {
        println!("DRY Start @({x},{y})");
        return Ok(());
    }
    require_front(student)?;
    if original != rect(student)? {
        return Err("Student window moved during OCR".into());
    }
    let click = format!(
        r#"tell application "System Events" to tell process "uGSOT Student" to click at {{{x}, {y}}}"#
    );
    checked(Command::new("/usr/bin/osascript").args(["-e", &click]))?;
    println!("clicked Start/Continue @({x},{y})");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn ocr_orders_controls_and_ignores_started_status() {
        let text = "0,0,30,30\tStarted, not submitted\n0,50,10,12\tContinue\n10,20,20,16\tStart →";
        assert_eq!(super::first_start_line(text), Some((20.0, 28.0)));
        assert_eq!(super::first_start_line("broken\tStart"), None);
    }
}
