# Handoff for FreePi — State Detection & Inspector

**Lane:** C — Screen-state extractor
**Owns:** `tools/**`
**Branches from:** `origin/buffy/live-harness` at `362d607`
**Current branch:** `freepi/state-tools` (create with: `git switch -c freepi/state-tools origin/buffy/live-harness`)

---

## Summary of Task

**Goal:** turn the page text into a model — build a read-only screen classifier that tells any downstream agent what screen the harness is on, without re-parsing prose by hand.

### 1. `tools/state.py` — screen classifier (stdlib only)

Create `tools/`; you own it. It reads the text that `./ugsot read` and `./ugsot header` produce on stdin (or from files) and answers one question: **which screen is this?** It must be pure, deterministic and testable with fixtures — no AppleScript, no app access inside the library.

**Classes to detect, with the evidence each one needs:**

| Class | Evidence |
|---|---|
| `collapsed` | node count 1–17 |
| `sidebar_only` | 137 |
| `course_grid` | 394–396 (semester 1 grid) |
| `subject_page` | 1162–1174 |
| `lecture_video` | node count 1 and an `AXHelpTag`; note that AX is suspended here and `Escape` restores it |
| `assessment_list` | contains `Assessments`, `To do N`, `All N` |
| `attempt_web` | `Live preview` + `index.html`/`styles.css` tabs |
| `attempt_mcq` | `QUESTION n OF m` + `CHOOSE ONE ANSWER` |
| `attempt_lab` | `LINUX LAB` and/or `Machine ready — you are root` |
| `results` | `Score` and `/ 100 %` |
| `unknown` | never guess; return `unknown` with the nearest failed evidence |

**Interface (keep it boring):**

```bash
python3 tools/state.py --text FILE          # prints one class name + confidence
python3 tools/state.py --json FILE          # {"state": ..., "evidence": [...], "confidence": ...}
```

Every classification must cite the literal substring(s) that decided it.

### 2. `tools/selftest.sh`

Runs the classifier over every file in `tools/fixtures/`, compares against the expected class in `tools/fixtures/expected.tsv`, prints `ok`/`FAIL` per case and exits non-zero on any failure.

Must pass on a machine with no app installed.

### 3. `tools/fixtures/`

Capture real `./ugsot read` output **read-only** for each class (that is allowed — it is a read) and strip anything personally identifying (names, emails, scores tied to a person, chat text).

At least one fixture per class above, plus one deliberately ambiguous fixture that must classify as `unknown`.

Redact nothing structural; strip any personal names if present.

### 4. `tools/README.md`

Document your schema: field meanings, how each screen is detected, and what is deliberately not modelled. Do not edit the root `README.md` (that is Lane A's).

### 5. Knowledge doc

Write `docs/STATE_DETECTION.md`: the class table, the exact literals used, the node-count fingerprints, how to add a fixture when a new screen appears, and one command to verify each claim.

---

## What Is Done — Do Not Re-touch

- `tools/` — your territory; do not let OpenCode or Claude modify.
- `tools/state.py` — stdlib only, no third-party packages.
- `tools/selftest.sh` — green with app closed.
- `tools/fixtures/` — real captures, redacted.

---

## What Is Blocked / Unverified

- Live capture against the running app: `python3 tools/state.py --text <(./ugsot read)` should work read-only, but the classifier has not yet been exercised against a live session. Do not assume classifications are correct until `selftest.sh` passes over real fixtures.
- The `attempt_lab` class detection: `LINUX LAB` and `Machine ready — you are root` may appear together or separately; the exact literals need to be verified against live captures.

---

## PR Checklist

- [ ] `python3 tools/state.py --text tools/fixtures/<f>` works for every fixture
- [ ] `./tools/selftest.sh` green with app closed
- [ ] At least one fixture per class above, plus one `unknown` fixture
- [ ] `tools/README.md` documenting the schema and detection literals
- [ ] `docs/STATE_DETECTION.md` written with class table and verification commands
- [ ] Commit on `freepi/state-tools`, push, report using the report format from `AGENT_BRIEF.md` §11.

---

## Report Format (use it in the PR body and in your final message)

```text
LANE: freepi
DONE: tools/state.py screen classifier (stdlib only), tools/selftest.sh, tools/fixtures/ with one unknown case, docs/STATE_DETECTION.md — verified by `python3 tools/state.py --text <fixture>` and `./tools/selftest.sh`
MEASURED: n fixtures created, m passing; unknown fixture correctly classified
FILES: tools/state.py, tools/selftest.sh, tools/fixtures/<files>, docs/STATE_DETECTION.md, tools/README.md
LEFT: live app classification not yet verified; attempt_lab exact literals not confirmed
FOUND: issue freepi-001: ambiguous screen classification when both `LINUX LAB` and `you are root` appear
```