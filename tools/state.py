#!/usr/bin/env python3
"""state.py — uGSOT screen classifier (Lane C / FreePi).

Standard library only. Read-only: it never sends input to the app; --live
shells out exclusively to `./ugsot read` and `./ugsot header`.

Classifies a screen capture into one of 11 classes and cites the literal
substring(s) that decided the classification:

  collapsed | sidebar_only | course_grid | subject_page | lecture_video |
  assessment_list | attempt_web | attempt_mcq | attempt_lab | results |
  unknown

Usage:
  python3 tools/state.py --text FILE   # classify a capture file
  python3 tools/state.py --json FILE   # classify a {"read": ..., "header": ...} bundle
  python3 tools/state.py --live        # capture read+header via ./ugsot (read-only)

Output: one JSON object on stdout:
  {"state": ..., "evidence": [...], "confidence": "high|medium|low",
   "nodes": <int|null>, "source": "..."}

Matching normalizes NBSP (U+00A0) and zero-width chars; cited evidence is in
normalized form. `unknown` is a valid, honest answer and carries empty
evidence by design — nothing is printed that was not observed.
"""

import argparse
import json
import re
import subprocess
import sys

STRIP_RE = re.compile(r"STRIP\s+submitted=(\d+)\s+total=(\d+)\s+radios=(\d+)\s+nodes=(\d+)")
QUESTION_RE = re.compile(r"QUESTION\s+\d+\s+OF\s+\d+", re.I)
ALL_N_RE = re.compile(r"\bAll\s+\d+\b")
SLASH_100_RE = re.compile(r"/\s*100\b")


def norm(s):
    """Normalize for matching only: NBSP / zero-width chars -> plain form."""
    return s.replace("\u00a0", " ").replace("\u200b", "").replace("\ufeff", "")


def classify(text, source):
    t = norm(text)
    evidence = []
    m = STRIP_RE.search(text)
    nodes = int(m.group(4)) if m else None
    strip_line = m.group(0).strip() if m else None

    def has(literal):
        # Non-recording membership test for compound conditions, so a failed
        # check never leaves partial literals in the evidence.
        return literal in t

    def hit(literal):
        if has(literal):
            evidence.append(literal)
            return True
        return False

    def nodes_in(lo, hi):
        return nodes is not None and lo <= nodes <= hi

    # 1. results — the Results tab prints a rubric with a /100 score line.
    if hit("Score:") and SLASH_100_RE.search(t):
        return out("results", evidence, "high", nodes, source)
    # 2. lecture_video — AX tree suspended: COUNT 1 + AXHelpTag (Escape restores).
    if nodes == 1:
        evidence.append(strip_line or "STRIP nodes=1")
        return out("lecture_video", evidence, "high", nodes, source)
    if hit("AXHelpTag"):
        return out("lecture_video", evidence, "high", nodes, source)
    # 3. attempt_lab — Coding Lab terminal page.
    if hit("LINUX LAB") or hit("Machine ready"):
        return out("attempt_lab", evidence, "high", nodes, source)
    # 4. attempt_web — web item: the Live preview pane (file tabs when present).
    if hit("Live preview"):
        for extra in ("index.html", "styles.css"):
            if extra in t:
                evidence.append(extra)
        return out("attempt_web", evidence, "high", nodes, source)
    # 5. attempt_mcq — QUESTION n OF m header / CHOOSE ONE ANSWER marker.
    qm = QUESTION_RE.search(t)
    if qm:
        evidence.append(qm.group(0))
        return out("attempt_mcq", evidence, "high", nodes, source)
    if hit("CHOOSE ONE ANSWER"):
        return out("attempt_mcq", evidence, "high", nodes, source)
    # 6. assessment_list — Assessments tab with the To do (NBSP!) / All filters.
    #    Membership is tested without recording; only a full match records all
    #    three literals, so failed compound checks never pollute evidence.
    if has("Assessments") and has("To do"):
        an = ALL_N_RE.search(t)
        if an:
            evidence.extend(["Assessments", "To do", an.group(0)])
            return out("assessment_list", evidence, "high", nodes, source)
    # 7. course_grid — "My Courses" is in the sidebar of EVERY page, so the
    #    394-396 node fingerprint does the deciding.
    if has("My Courses") and nodes_in(390, 400):
        evidence.append("My Courses")
        if strip_line:
            evidence.append(strip_line)
        return out("course_grid", evidence, "high", nodes, source)
    # 8-10. node-count fingerprints (measured by Buffy, 12 Dec); the STRIP
    # line is the literal that decided these.
    if nodes_in(1150, 1180):
        evidence.append(strip_line or "nodes 1150-1180")
        return out("subject_page", evidence, "medium", nodes, source)
    if nodes_in(130, 145):
        evidence.append(strip_line or "nodes 130-145")
        return out("sidebar_only", evidence, "medium", nodes, source)
    if nodes_in(2, 17):
        evidence.append(strip_line or "nodes 2-17")
        return out("collapsed", evidence, "medium", nodes, source)
    # 11. unknown — honest fallback; evidence stays empty on purpose.
    return out("unknown", evidence, "low", nodes, source)


def out(state, evidence, confidence, nodes, source):
    return {
        "state": state,
        "evidence": evidence,
        "confidence": confidence,
        "nodes": nodes,
        "source": source,
    }


def main():
    ap = argparse.ArgumentParser(description="uGSOT screen classifier (read-only)")
    group = ap.add_mutually_exclusive_group(required=True)
    group.add_argument("--text", help="capture file (./ugsot read [+ header] output)")
    group.add_argument("--json", help='JSON bundle {"read": ..., "header": ...}')
    group.add_argument("--live", action="store_true",
                       help="capture via ./ugsot read+header (read-only)")
    args = ap.parse_args()

    if args.text:
        with open(args.text, encoding="utf-8", errors="replace") as f:
            text = f.read()
        src = "text:" + args.text
    elif args.json:
        with open(args.json, encoding="utf-8") as f:
            bundle = json.load(f)
        text = bundle.get("read", "") + "\n" + bundle.get("header", "")
        src = "json:" + args.json
    else:
        try:
            read_out = subprocess.run(["./ugsot", "read"], capture_output=True,
                                      text=True, timeout=60).stdout
            header_out = subprocess.run(["./ugsot", "header"], capture_output=True,
                                        text=True, timeout=60).stdout
        except (subprocess.SubprocessError, OSError) as e:
            print("state: live capture failed: %s" % e, file=sys.stderr)
            sys.exit(1)
        if not read_out.strip():
            print("state: live read is empty (AX tree collapsed? app running?)",
                  file=sys.stderr)
            sys.exit(1)
        text = read_out + "\n" + header_out
        src = "live"

    print(json.dumps(classify(text, src), ensure_ascii=False))


if __name__ == "__main__":
    main()
