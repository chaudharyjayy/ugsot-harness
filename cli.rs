use super::*;

type Result<T> = std::result::Result<T, String>;

const HELP: &str = "\
Usage: ./ugsot <command> [arguments]
  Inspect   header | read | brief [--problem] [--json] | quiz | desc | editor
            question [--json]    (foreground Student text and accessible labels)
            strip | options | radios | list [text] | find <text> | dump [max] | state
  Navigate  focus | nav <text> | open-todo <course> | scroll [lines] | back
            press <text> | pressn <n> <text> | pressexact <text> | click | clickn
  Student   start | pick <n> | next | prev | goto <n> | gotoname <text>
            run | submitcode | results | finish | confirm
  Files     code <file> | web <html> <css> | webinline <html> | webpaste <file>|--check
            shot [path]
  Exam      exam status [--json]    (application status only)
Append --dry to preview a Student action without pressing a control.";

fn usage(message: &str) -> ! {
    eprintln!("ugsot: {message}");
    std::process::exit(2)
}

fn index(s: &str) -> usize {
    s.parse()
        .ok()
        .filter(|v| *v > 0)
        .unwrap_or_else(|| usage("expected a positive index"))
}

fn validate(cmd: &str, args: &[&str]) {
    let valid = match cmd {
        "brief" => args.iter().all(|s| matches!(*s, "--json" | "--problem")),
        "question" => matches!(args, [] | ["--json"]),
        "exam" => matches!(args, ["status"] | ["status", "--json"]),
        "press" | "pressexact" | "nav" | "find" | "gotoname" => !args.join(" ").trim().is_empty(),
        "open-todo" | "code" | "webinline" | "webpaste" => {
            args.len() == 1 && !args[0].trim().is_empty()
        }
        "pressn" => args.len() >= 2 && index(args[0]) > 0 && !args[1..].join(" ").trim().is_empty(),
        "goto" => args.len() == 1 && index(args[0]) > 0,
        "pick" => args.len() == 1 && index(args[0]) <= 8,
        "web" => args.len() == 2,
        "list" => true,
        "scroll" => args.is_empty() || (args.len() == 1 && args[0].parse::<i32>().is_ok()),
        "dump" => args.is_empty() || (args.len() == 1 && args[0].parse::<usize>().is_ok()),
        "shot" | "nav-target" => args.len() <= 1,
        "focus" | "read" | "quiz" | "header" | "desc" | "results" | "options" | "radios"
        | "next" | "prev" | "state" | "finish" | "confirm" | "back" | "strip" | "start" | "run"
        | "submitcode" | "editor" => args.is_empty(),
        _ => false,
    };
    if !valid {
        usage(&format!(
            "invalid command or arguments for {cmd}. Try ./ugsot --help"
        ));
    }
}

pub(super) fn run(argv: Vec<String>) -> Result<()> {
    let Some(command) = argv.first() else {
        usage(HELP)
    };
    if matches!(command.as_str(), "--help" | "-h" | "help") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = match command.as_str() {
        "click" => "press",
        "clickn" => "pressn",
        other => other,
    };
    let args: Vec<_> = argv[1..]
        .iter()
        .map(String::as_str)
        .filter(|s| !matches!(*s, "--dry" | "--dry-run" | "-n" | "dry-run"))
        .collect();
    let dry = args.len() + 1 != argv.len();
    validate(cmd, &args);
    match cmd {
        "exam" => return desktop::exam_status(args.contains(&"--json")),
        "state" => return desktop::state(),
        "focus" | "webpaste" | "scroll" | "shot" | "code" | "web" | "webinline" if dry => {
            println!("DRY {cmd} {args:?}");
            return Ok(());
        }
        "webpaste" => return desktop::webpaste(args[0]),
        "focus" => desktop::activate()?,
        _ => {}
    }
    let student = Student::connect(cmd == "focus")?;
    match cmd {
        "focus" => {
            println!("{}", desktop::bounds(&student)?);
            header(&student.snapshot(false));
            return Ok(());
        }
        "shot" => return desktop::shot(&student, args.first().copied()),
        "scroll" => return desktop::scroll(&student, args.first().copied().unwrap_or("-10")),
        "code" | "web" | "webinline" => return desktop::paste_files(&student, cmd, &args),
        "open-todo" => return open_todo(&student, args[0], dry),
        "question" => desktop::require_front(&student)?,
        _ => {}
    }

    let geometry = !matches!(
        cmd,
        "brief" | "question" | "read" | "quiz" | "desc" | "editor" | "header" | "strip"
    );
    let nodes = student.snapshot(geometry);
    if nodes.len() <= 10 && !matches!(cmd, "header" | "dump" | "find" | "list") {
        return Err("Student accessibility content unavailable after refresh".into());
    }
    match cmd {
        "header" => header(&nodes),
        "question" => {
            desktop::require_front(&student)?;
            question::show(&nodes, args.contains(&"--json"))?;
        }
        "brief" => {
            show_brief(
                &nodes,
                args.contains(&"--problem"),
                args.contains(&"--json"),
            );
        }
        "read" | "quiz" | "desc" => text(&nodes)?,
        "editor" => {
            let n = nodes
                .iter()
                .find(|n| n.role == "AXTextArea")
                .ok_or("no editor found")?;
            println!("{}", n.value);
        }
        "dump" => {
            let max = args
                .first()
                .and_then(|n| n.parse().ok())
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
        "list" | "find" => list(&nodes, cmd, &args.join(" "))?,
        "options" | "radios" => {
            let choices = radios(&nodes);
            if choices.is_empty() {
                return Err("no radio options found".into());
            }
            for n in choices {
                let (x, y) = (n.x as i64, n.y as i64);
                if cmd == "options" {
                    println!(
                        "RADIO @({x},{y}) title='[{}]' desc='[{}]' value='{}'",
                        n.title, n.desc, n.value
                    );
                } else {
                    println!("RADIO @({x},{y}) title='{}' value='{}'", n.title, n.value);
                }
            }
        }
        "strip" => {
            for (i, n) in nodes.iter().filter(|n| is_strip_circle(n)).enumerate() {
                let status = strip_status(&n.desc).unwrap();
                println!("Q{} {}", i + 1, status);
            }
        }
        _ => {
            let target = select(&nodes, cmd, &args)?;
            if let Some(n) = target {
                activate_node(&student, n, cmd, dry)?;
            } else if cmd == "start" {
                desktop::start_from_ocr(&student, dry)?;
            } else {
                return Err(format!("{cmd}: target not found"));
            }
            if !dry && matches!(cmd, "nav" | "results") {
                let after = wait_for_change(&student, &nodes)?;
                if cmd == "nav" {
                    header(&after);
                } else {
                    text(&after)?;
                }
            }
        }
    }
    Ok(())
}

fn text(nodes: &[Node]) -> Result<()> {
    let mut lines = nodes
        .iter()
        .filter(|n| n.role == "AXStaticText" && !n.value.is_empty())
        .peekable();
    if lines.peek().is_none() {
        return Err("no readable Student text".into());
    }
    for n in lines {
        println!("{}", n.value);
    }
    Ok(())
}

fn header(nodes: &[Node]) {
    let keys = [
        "Post-class",
        "Pre-class",
        "assessment",
        "ASSESSMENT",
        "QUESTION",
        "PRACTICE",
        "Answer saved",
        "Score",
        "Passed",
        "questions answered",
        "All caught up",
        "Nothing to submit",
        "to submit",
        "Submit",
        "best",
        "Lecture",
        "lecture",
    ];
    for n in nodes {
        if n.role == "AXStaticText" && keys.iter().any(|k| n.value.contains(k)) {
            println!("{}", n.value);
        }
    }
    let circles = nodes.iter().filter(|n| is_strip_circle(n));
    let total = circles.clone().count();
    let submitted = circles
        .filter(|n| strip_status(&n.desc) == Some("submitted"))
        .count();
    println!(
        "STRIP submitted={submitted} total={total} radios={} nodes={}",
        radios(nodes).len(),
        nodes.len()
    );
}

fn list(nodes: &[Node], cmd: &str, needle: &str) -> Result<()> {
    let mut count = 0;
    for n in nodes {
        if (cmd == "list" && !is_pressable(n)) || !matches_contains(n, needle) {
            continue;
        }
        count += 1;
        let (cx, cy) = center(n);
        if cmd == "list" {
            println!(
                "#{count} {} @({cx},{cy}) {}x{} title='{}' desc='{}' value='{}'",
                n.role, n.w as i64, n.h as i64, n.title, n.desc, n.value
            );
        } else {
            println!(
                "{} @({},{}) center=({cx},{cy}) title='{}' desc='{}' value='{}'",
                n.role, n.x as i64, n.y as i64, n.title, n.desc, n.value
            );
        }
    }
    if count == 0 {
        return Err(format!("{cmd}: no matches"));
    }
    Ok(())
}

pub(super) fn radios(nodes: &[Node]) -> Vec<&Node> {
    // The attempt tab itself is an AXRadioButton. It is never an answer.
    let mut choices: Vec<_> = nodes
        .iter()
        .filter(|n| n.role == "AXRadioButton" && !matches_exact(n, "Attempt Close Attempt"))
        .collect();
    if choices.iter().any(|n| n.w > 0.0 && n.h > 0.0) {
        choices.retain(|n| n.w > 0.0 && n.h > 0.0);
    }
    choices
}

fn select<'a>(nodes: &'a [Node], cmd: &str, args: &[&str]) -> Result<Option<&'a Node>> {
    let button = |label: &str| {
        nodes
            .iter()
            .find(|n| n.role == "AXButton" && matches_exact(n, label))
    };
    let named = |label: &str| {
        nodes
            .iter()
            .find(|n| n.role == "AXButton" && matches_contains(n, label))
    };
    Ok(match cmd {
        "nav-target" => {
            return navigation_target(nodes, args.first().copied()).map_err(String::from)
        }
        "pick" => radios(nodes).get(index(args[0]) - 1).copied(),
        "goto" => nodes
            .iter()
            .filter(|n| is_strip_circle(n))
            .nth(index(args[0]) - 1),
        "gotoname" => {
            let label = args.join(" ");
            let name = normalize_whitespace(&label);
            nodes.iter().find(|n| {
                is_strip_circle(n) && normalize_whitespace(&n.desc).contains(name.as_ref())
            })
        }
        "next" => named("Next question"),
        "prev" => named("Previous question"),
        "finish" => named("Finish assessment").or_else(|| button("Finish")),
        "confirm" => {
            let dialog = nodes.iter().any(|n| {
                n.role == "AXDialog"
                    || n.value.contains("Every question is answered")
                    || n.value.contains("Finish this session?")
            });
            if dialog {
                nodes
                    .iter()
                    .rev()
                    .find(|n| n.role == "AXButton" && matches_exact(n, "Finish"))
                    .or_else(|| button("Confirm"))
            } else {
                button("Confirm")
            }
        }
        "back" => button("Back").or_else(|| {
            nodes.iter().find(|n| {
                n.role == "AXButton"
                    && (n.title.starts_with("Back ") || n.desc.starts_with("Back "))
            })
        }),
        "run" => button("Run"),
        "submitcode" => button("Submit"),
        "results" => nodes
            .iter()
            .find(|n| is_pressable(n) && matches_exact(n, "Results")),
        "start" => nodes.iter().find(|n| {
            is_pressable(n)
                && [&n.title, &n.desc, &n.value]
                    .iter()
                    .any(|s| matches!(s.split_whitespace().next(), Some("Start" | "Continue")))
        }),
        "press" | "pressexact" | "pressn" | "nav" => {
            let (position, label) = if cmd == "pressn" {
                (index(args[0]), args[1..].join(" "))
            } else {
                (1, args.join(" "))
            };
            nodes
                .iter()
                .filter(|n| {
                    is_pressable(n)
                        && if cmd == "pressexact" {
                            matches_exact(n, &label)
                        } else {
                            matches_contains(n, &label)
                        }
                })
                .nth(position - 1)
        }
        _ => return Err(format!("unsupported command {cmd}")),
    })
}

fn activate_node(student: &Student, n: &Node, command: &str, dry: bool) -> Result<()> {
    let (x, y) = center(n);
    if dry {
        println!(
            "DRY would press {command} @({x},{y}) role={} title='{}' desc='{}'",
            n.role, n.title, n.desc
        );
        return Ok(());
    }
    desktop::require_front(student)?;
    let err = press(n.el);
    if err != AX_SUCCESS {
        return Err(format!("{command}: AXPress failed ({err})"));
    }
    println!("pressed {command} @({x},{y})");
    Ok(())
}

fn wait_for_change(student: &Student, before: &[Node]) -> Result<Vec<Node>> {
    let labels = |n: &Node| n.role == "AXStaticText" && !n.value.is_empty();
    for delay in [100, 150, 250, 500, 800] {
        std::thread::sleep(Duration::from_millis(delay));
        let after = student.snapshot(false);
        let mut text = after
            .iter()
            .filter(|n| labels(n))
            .map(|n| &n.value)
            .peekable();
        if text.peek().is_some() && !text.eq(before.iter().filter(|n| labels(n)).map(|n| &n.value))
        {
            return Ok(after);
        }
    }
    Err("press sent but the page change could not be verified".into())
}

fn open_todo(student: &Student, course: &str, dry: bool) -> Result<()> {
    let full_title = format!("Open course: {course}");
    for target in [
        Some("My Courses"),
        Some(full_title.as_str()),
        Some("Assessments"),
        None,
    ] {
        let mut pressed = false;
        for delay in [0, 150, 350, 700] {
            std::thread::sleep(Duration::from_millis(delay));
            let nodes = student.snapshot(false);
            if let Some(n) = navigation_target(&nodes, target)? {
                activate_node(student, n, target.unwrap_or("To do"), dry)?;
                if dry {
                    return Ok(());
                }
                pressed = true;
                break;
            }
        }
        if !pressed {
            return Err(format!("missing control: {}", target.unwrap_or("To do")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(role: &str, title: &str) -> Node {
        Node {
            el: std::ptr::null(),
            depth: 0,
            role: role.into(),
            title: title.into(),
            desc: String::new(),
            value: String::new(),
            x: 0.0,
            y: 0.0,
            w: 90.0,
            h: 30.0,
            real_x: 0.0,
            real_y: 0.0,
            real_w: 0.0,
            real_h: 0.0,
        }
    }

    #[test]
    fn picker_and_options_share_indices_without_the_attempt_tab() {
        let nodes = [
            control("AXRadioButton", "Attempt Close Attempt"),
            control("AXRadioButton", "A"),
            control("AXRadioButton", "B"),
        ];
        assert_eq!(radios(&nodes).len(), 2);
        let chosen = select(&nodes, "pick", &["2"]).unwrap().unwrap();
        assert_eq!(chosen.title, "B");
        assert!(select(&nodes, "pick", &["3"]).unwrap().is_none());
    }

    #[test]
    fn duplicate_labels_use_the_requested_position() {
        let nodes = [control("AXButton", "A"), control("AXButton", "A")];
        let second = select(&nodes, "pressn", &["2", "A"]).unwrap().unwrap();
        assert!(std::ptr::eq(second, &nodes[1]));
    }

    #[test]
    fn confirm_requires_the_dialog_and_selects_its_finish() {
        let mut nodes = vec![control("AXButton", "Finish")];
        assert!(select(&nodes, "confirm", &[]).unwrap().is_none());
        nodes.push(control("AXDialog", ""));
        nodes.push(control("AXButton", "Finish"));
        let finish = select(&nodes, "confirm", &[]).unwrap().unwrap();
        assert!(std::ptr::eq(finish, &nodes[2]));
    }

    #[test]
    fn selected_text_and_action_use_the_same_strip_order() {
        let mut nodes = [control("AXButton", ""), control("AXButton", "")];
        nodes[0].desc = "One:\u{00a0}Attempted".into();
        nodes[1].desc = "Two: Submitted".into();
        assert_eq!(strip_status(&nodes[0].desc), Some("attempted"));
        let second = select(&nodes, "goto", &["2"]).unwrap().unwrap();
        assert!(std::ptr::eq(second, &nodes[1]));
    }

    #[test]
    fn executable_and_pid_must_both_match() {
        let ps = format!("  4 {EXAM}\n  7 {STUDENT} Helper\n  12 {STUDENT}\n");
        assert_eq!(process_id(&ps, STUDENT, None), Some(12));
        assert_eq!(process_id(&ps, EXAM, None), Some(4));
        assert_eq!(process_id(&ps, STUDENT, Some(4)), None);
        assert_eq!(process_id(&ps, STUDENT, Some(7)), None);
    }

    #[test]
    fn exact_press_matches_nonbreaking_space() {
        let nodes = [control("AXButton", "To\u{a0}do 8")];
        assert!(select(&nodes, "pressexact", &["To do 8"])
            .unwrap()
            .is_some());
        assert!(select(&nodes, "pressexact", &["To do"]).unwrap().is_none());
    }
}
