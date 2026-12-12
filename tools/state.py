#!/usr/bin/env python3
"""state.py - read-only screen-state extractor for the ugsot harness.

Lane C (FreePi). Emits ONE JSON object describing the screen the uGSOT app is
showing, derived ONLY from read-only `ugsot` output (read, header, list,
radios). This script never sends input to the app: it shells out exclusively
to read-only subcommands, so it cannot press, pick, focus, start or finish.

Usage:
  python3 tools/state.py                              # live capture via ./ugsot
  python3 tools/state.py --fixture NAME               # parse tools/fixtures/NAME.*
  python3 tools/state.py --fixtures-dir DIR           # override fixture location
  python3 tools/state.py [--fixture NAME] --verify    # also assert invariants
  python3 tools/state.py --ugsot /path/to/ugsot       # override harness path

Schema is documented in tools/README.md. Unknown is a valid, honest answer:
nothing is emitted that was not observed in the captured text.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

LIST_RE = re.compile(r"^#(\d+)\s+(AX\w+)\s+@\(([-0-9.,\s]+)\)\s+([0-9.]+x[0-9.]+)")
STATUS_RE = re.compile(r"^(.+): (Not attempted|Attempted|Submitted)$")
SCORE_LINE_RE = re.compile(r"Score:\s*(\d+)\s*/\s*(\d+)")
CHECK_SCORE_RE = re.compile(r"^(\d+)\s*/\s*(\d+)\s*$")
QUESTION_RE = re.compile(r"QUESTION\s+(\d+)\s+OF\s+(\d+)", re.I)
STRIP_RE = re.compile(r"STRIP\s+submitted=(\d+)\s+total=(\d+)\s+radios=(\d+)\s+nodes=(\d+)")
RADIO_RE = re.compile(r"^RADIO\s+@\(([^)]*)\)\s+(.*)$")
COUNTDOWN_RE = re.compile(r"^\d{2}:\d{2}:\d{2}$")
POINTS_RE = re.compile(r"^(.+?)\s*\xb7\s*(\d+)\s*pts\s*$")

WEB_FILES = ("index.html", "styles.css", "script.js")
KNOWN_SCREENS = ["grid", "course-lectures", "course-assessments",
                 "attempt", "rubric", "unknown"]

SIDEBAR = {
    "Dashboard", "My Courses", "Homework", "AI Chat", "My Library",
    "Class Calendar", "Attendance", "My Exams", "Coding Lab", "IDE",
    "upStart Labs", "ICPC Accelerator", "Open Source", "Leaderboard",
    "Notice", "Messages", "Mentor", "Office hours", "Leave", "QRS",
    "Badges", "Arena", "Events", "Fee Details", "Hostel Booking",
    "My Documents", "What's new", "Support", "Profile", "Settings",
    "Sign out", "Switch to the light theme", "Back to lecture", "Notes",
}


def norm(s):
    """Normalise for MATCHING only (NBSP / zero-width). Never alters kept text."""
    return (s.replace("\u00a0", " ").replace("\u200b", "")
             .replace("\ufeff", "").strip())


def split_attrs(rest):
    """Parse ` title='..' desc='..' value='..'` tolerating apostrophes inside
    values (the markers themselves are unambiguous separators)."""
    out = {"title": "", "desc": "", "value": ""}
    marks = sorted((rest.find(" %s='" % k), k) for k in out if rest.find(" %s='" % k) >= 0)
    for n, (i, key) in enumerate(marks):
        start = i + len(key) + 3
        end = marks[n + 1][0] if n + 1 < len(marks) else len(rest)
        val = rest[start:end]
        if val.endswith("'"):
            val = val[:-1]
        out[key] = val
    return out


def run_ugsot(ugsot, args):
    return subprocess.run([ugsot] + args, capture_output=True, text=True,
                          timeout=60).stdout


def parse_header(text):
    lines = [l for l in text.splitlines()]
    h = {"attempt_header": bool(lines) and lines[0].strip() == "ASSESSMENT",
         "policy": lines[1].strip() if len(lines) > 1 else "", "strip": None}
    m = STRIP_RE.search(text)
    if m:
        s, t, r, n = (int(g) for g in m.groups())
        h["strip"] = {"submitted": s, "total": t, "radios": r, "nodes": n}
    return h


def parse_list(text):
    nodes, items = [], []
    for line in text.splitlines():
        m = LIST_RE.match(line)
        if not m:
            continue
        attrs = split_attrs(line[m.end():])
        node = {"n": int(m.group(1)), "role": m.group(2),
                "pos": m.group(3).replace(" ", ""), "size": m.group(4)}
        node.update(attrs)
        nodes.append(node)
        sm = STATUS_RE.match(attrs["desc"])
        if sm:
            items.append({"stem": sm.group(1).strip(), "status": sm.group(2)})
    return nodes, items


def parse_radios(text):
    opts = []
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        m = RADIO_RE.match(line)
        if m:
            a = split_attrs(" " + m.group(2))
            opts.append({"letter": a["title"].strip(), "text": a["value"].strip()})
        else:
            opts.append({"letter": "", "text": line})
    return opts


def parse_read(text):
    lines = text.splitlines()
    f = {"nav_locked": any("Exam in progress" in l for l in lines),
         "countdown": None, "question": None, "flavour": None,
         "policies": [], "title": None, "points": None}
    m = QUESTION_RE.search(text)
    if m:
        f["question"] = {"n": int(m.group(1)), "of": int(m.group(2))}
    for l in lines:
        if COUNTDOWN_RE.match(l.strip()) and f["countdown"] is None:
            f["countdown"] = l.strip()
    joined = norm(text)
    if "marked on its own" in joined:
        f["flavour"] = "in-class-after-class"
    elif "not graded" in joined.lower():
        f["flavour"] = "in-class-practice"
    elif "Post-class" in text or "Submitted \u2014 you scored" in text:
        f["flavour"] = "post-class"
    for l in lines:
        if any(k in l for k in ("Saves automatically", "Submit as often",
                                "Tab switches", "Closes in")):
            f["policies"].append(l.strip())
    for i, l in enumerate(lines):
        pm = POINTS_RE.match(l.strip())
        if pm:
            f["points"] = int(pm.group(2))
            f["title"] = lines[i - 1].strip() if i > 0 else None
            break
    return f


def parse_rubric(text):
    """Each check prints text lines then `n / max`. The label/reason split is
    not pinned yet, so `check` is the nearest preceding text line (documented
    in tools/README.md)."""
    entries, prev1, prev2 = [], "", ""
    for line in text.splitlines():
        s = line.strip()
        m = CHECK_SCORE_RE.match(s)
        if m and prev1 and not CHECK_SCORE_RE.match(prev1):
            entries.append({"check": prev1, "score": int(m.group(1)),
                            "max": int(m.group(2)), "context": prev2 or None})
            prev1, prev2 = "", ""
            continue
        if s:
            prev2, prev1 = prev1, s
    total = None
    tm = SCORE_LINE_RE.search(text)
    if tm:
        total = {"score": int(tm.group(1)), "max": int(tm.group(2))}
    return entries, total


def detect_item_kind(read_f, text, nodes, options, strip_radios):
    if "Live preview" in text or any(n["title"] in WEB_FILES for n in nodes):
        return "web"
    if "class Solution" in text:
        return "code"
    if options or (strip_radios or 0) > 0:
        return "mcq"
    return None


def detect_screen(read_t, header, rubric_entries, rubric_total, nodes):
    if (rubric_total is not None and rubric_total["max"] == 100) or len(rubric_entries) >= 3:
        return "rubric"
    if header["attempt_header"] or header["strip"] is not None:
        return "attempt"
    descs = [norm(d["desc"]) for d in nodes if d["desc"]]
    if any("Start after-class attempt" in d for d in descs) or \
       any(norm(d).startswith("To do") for d in descs):
        return "course-assessments"
    if any("Start Assessment" in d for d in descs) and "Lecture" in read_t:
        return "course-lectures"
    if "My Courses" in read_t and "Semester" in read_t:
        return "grid"
    return "unknown"


def build_model(read_t, header_t, list_t, radios_t, source):
    header = parse_header(header_t)
    nodes, items = parse_list(list_t)
    options = parse_radios(radios_t)
    read_f = parse_read(read_t)
    rubric_entries, rubric_total = parse_rubric(read_t)
    strip = header["strip"] or {}
    kind = detect_item_kind(read_f, read_t, nodes, options, strip.get("radios"))
    attempt = None
    if header["attempt_header"] or header["strip"] is not None:
        attempt = {
            "kind": read_f["flavour"],
            "items_total": strip.get("total"),
            "items_done": strip.get("submitted"),
            "question": ({"n": read_f["question"]["n"],
                          "of": read_f["question"]["of"],
                          "kind": kind} if read_f["question"] else None),
            "item_kinds_observed": ({kind: 1} if kind else {}),
            "countdown": read_f["countdown"],
            "nav_locked": read_f["nav_locked"],
        }
    current_item = None
    if kind:
        files = [n["title"] for n in nodes if n["title"] in WEB_FILES]
        current_item = {"kind": kind, "title": read_f["title"],
                        "points": read_f["points"], "files": files}
    screen = detect_screen(read_t, header, rubric_entries, rubric_total, nodes)
    warnings = []
    if screen == "rubric" and rubric_entries and len(rubric_entries) < 10:
        warnings.append("rubric capture looks abbreviated (<10 checks); "
                        "sum invariant not enforced")
    return {
        "screen": screen,
        "source": source,
        "attempt": attempt,
        "current_item": current_item,
        "items": items,
        "options": options,
        "rubric": rubric_entries,
        "rubric_total": rubric_total,
        "policies": list(dict.fromkeys(
            ([header["policy"]] if header["policy"] else []) + read_f["policies"])), 
        "evidence": {"read_lines": len(read_t.splitlines()),
                     "radios_lines": len([l for l in radios_t.splitlines() if l.strip()]),
                     "list_nodes": len(nodes),
                     "header_lines": len(header_t.splitlines())},
        "warnings": warnings,
    }


def verify(model):
    """Return a list of invariant violations (empty list == pass)."""
    fails = []
    if model["screen"] not in KNOWN_SCREENS:
        fails.append("screen %r not in known set" % model["screen"])
    a = model.get("attempt") or {}
    total, done = a.get("items_total") or 0, a.get("items_done") or 0
    if total > 0 and not (a.get("question") or model.get("items")):
        fails.append("attempt has items_total=%d but no question and no item list" % total)
    if done > total:
        fails.append("items_done=%d exceeds items_total=%d" % (done, total))
    for e in model.get("rubric") or []:
        if not (0 <= e["score"] <= e["max"]):
            fails.append("rubric entry %r has score %d outside 0..%d"
                         % (e["check"], e["score"], e["max"]))
    t = model.get("rubric_total")
    entries = model.get("rubric") or []
    if t and t["max"] == 100 and len(entries) >= 10 and \
            sum(e["max"] for e in entries) != t["max"]:
        fails.append("rubric max values sum to %d, score line says /%d"
                     % (sum(e["max"] for e in entries), t["max"]))
    opts = model.get("options") or []
    letters = [o["letter"] for o in opts if o["letter"]]
    if opts and letters and all(len(l) == 1 and l.isupper() and l.isalpha() for l in letters):
        if letters != [chr(65 + i) for i in range(len(letters))]:
            fails.append("MCQ option letters not contiguous from A: %s" % letters)
    if model.get("evidence", {}).get("read_lines", 0) == 0 and model["screen"] != "unknown":
        fails.append("non-unknown screen with empty read capture")
    return fails


def load_fixtures(stem, fixtures_dir):
    def grab(kind):
        p = fixtures_dir / ("%s.%s.txt" % (stem, kind))
        return p.read_text() if p.exists() else ""
    return grab("read"), grab("header"), grab("list"), grab("radios")


def main():
    here = Path(__file__).resolve().parent
    ap = argparse.ArgumentParser(description="ugsot screen-state extractor (read-only)")
    ap.add_argument("--fixture", help="parse tools/fixtures/<name>.* instead of going live")
    ap.add_argument("--fixtures-dir", default=str(here / "fixtures"))
    ap.add_argument("--ugsot", default="./ugsot")
    ap.add_argument("--verify", action="store_true", help="assert invariants; exit 2 on violation")
    args = ap.parse_args()

    if args.fixture:
        fd = Path(args.fixtures_dir)
        read_t, header_t, list_t, radios_t = load_fixtures(args.fixture, fd)
        model = build_model(read_t, header_t, list_t, radios_t, "fixture:" + args.fixture)
    else:
        try:
            header_t = run_ugsot(args.ugsot, ["header"])
            read_t = run_ugsot(args.ugsot, ["read"])
            list_t = run_ugsot(args.ugsot, ["list", ""])
            radios_t = run_ugsot(args.ugsot, ["radios"])
        except (subprocess.SubprocessError, OSError) as e:
            print("state: live capture failed: %s" % e, file=sys.stderr)
            sys.exit(1)
        if not read_t.strip():
            print("state: live read is empty (AX tree collapsed? app running?)", file=sys.stderr)
            sys.exit(1)
        model = build_model(read_t, header_t, list_t, radios_t, "live")

    if args.verify:
        fails = verify(model)
        for f in fails:
            print("VERIFY FAIL: %s" % f, file=sys.stderr)
        if fails:
            print(json.dumps(model, indent=2, ensure_ascii=False))
            sys.exit(2)
        print("VERIFY PASS", file=sys.stderr)
    print(json.dumps(model, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
