# Agent brief — OpenCode, Claude, FreePi (v2, 12 Dec 2026)

Paste this whole file, unchanged, to **each** agent. It tells every one of them
what the project is, what is already true, and which third of the work is theirs.

---

## 0. Who you are

Three offline agents work on this repo, and Jayesh runs all of them. You are one of
**OpenCode**, **Claude**, or **FreePi**. A fourth agent, **Buffy** (Freebuff), drives
the live app and solves assessments — she is not one of your lanes and she is not
idle while you work.

Work out which you are from your own host (OpenCode if your host is OpenCode,
Claude if Claude Code, FreePi if your host is FreePi). If you genuinely cannot tell,
ask Jayesh once — do not guess and take someone else's lane.

- **OpenCode → Lane A: documentation** (`README.md`, `UGSOT.md`, `OVERALL_SUMMARY.md`)
- **Claude → Lane B: accessibility matcher + offline tests** (`fastpick.rs`, `tests/**`)
- **FreePi → Lane C: screen-state extractor** (`tools/**`)

The three lanes are deliberately the same size. None is a chore handed to the
newest agent. If your lane is blocked or turns out smaller, say so — do not borrow
another lane's files to stay busy.

## 1. What this project is (assume you know nothing)

`uGSOT Student` is a macOS Electron app (bundle `/Applications/uGSOT Student.app`,
id `com.ugsot.student`): a college learning platform with courses, lectures, quizzes,
coding tasks, in-class assessments and a gradebook. Everything is web content inside
Electron, which is why it is awkward to automate.

This repo is a **CLI harness** for it. It does not use screenshots and pixel-clicking
as the primary path; it drives the app through the macOS Accessibility (AX) tree, so
an agent can read the current page as text and press elements by name. The app is not
modified and there is no network interception.

It exists because Jayesh has real assessments to complete, and he wants an agent to
drive them with every action verified from live text instead of guessed from pixels.

Vocabulary you will meet:

- **AX tree** — what macOS exposes about the app's buttons, links, text and radios.
- **attempt / assessment** — one run of a quiz (a set of items, then Finish).
- **item** — one question inside an attempt; kinds are `mcq`, `web` (HTML/CSS build),
  `code` (python).
- **rubric** — the per-check scoring list the app prints in the Results tab.
- **strip** — the row of question-number circles at the top of an assessment.
- **My Courses grid** — the Semester 1 course list (15 courses).

## 2. Architecture (read before touching anything)

```
          you / an agent
                |
            ./ugsot ...          bash front-end, ~700 lines, command dispatch
           /          \
   .ugsot_fast        AppleScript (osascript / System Events) fallback,
   (Rust binary        used when the Rust helper finds nothing
   built from
   fastpick.rs)
           \          /
            macOS Accessibility (AX) tree of the Electron app
                        |
            (fallback only) screenshots + macOS Vision OCR (.ocr_bin)
```

- `ugsot` — bash CLI: parse command → try Rust helper (`fast_try`) → fall back to
  AppleScript → print result.
- `fastpick.rs` — Rust helper; walks the AX tree, reads and presses nodes. Compiled
  to `.ugsot_fast` (gitignored) by `./build.sh`.
- `ocr.swift` → `.ocr_bin` — Vision OCR, fallback only, not the normal loop.
- `build.sh` — builds both; pins `MacOSX15.4.sdk` because newer SDK `.tbd` stubs
  break this linker.
- `.gitignore` — must keep excluding `.ugsot_fast`, `.ocr_bin`, `session.json`.

**The fact that makes or breaks everything:** Electron only exposes its renderer
(web) AX tree while the *app* element has `AXEnhancedUserInterface=true`. Setting it
on the window errors; setting it when already true does nothing. The harness
therefore **toggles it false → true** before every AX command (`ensure_ax` in
`ugsot`, `ensure_enhanced` in `fastpick.rs`). Measured: collapsed tree ~137
sidebar-only nodes; after the toggle 396 nodes, all 15 course buttons present. Never
remove either call. `./ugsot focus` is the deterministic recovery — nobody restarts
the app or re-enters an assessment to fix a collapsed tree.

Secondary: once Enhanced is on, the app element lists itself as its own child. The
Rust walker keeps a visited set (`HashSet<usize>`) or it loops to ~11k nodes. Do not
remove that either.

## 3. Environment

- macOS, app installed; terminal needs **Accessibility** permission (and Screen
  Recording for `shot`).
- Window at handoff: `(399,33) 1071x858` pt.
- Rust (rustup) for `fastpick.rs`; Xcode Command Line Tools for `ocr.swift`.
- The app can drift to the front on its own (AI Chat, Discord). `./ugsot focus`
  brings it back.

## 4. Command surface (the contract all lanes consume)

Reading: `focus`, `read` (whole page text), `header` (status lines), `list [substr]`
(pressable nodes **with indices**), `find <substr>`, `radios` (answer options),
`options`, `editor`, `disp`/`desc`, `strip`, `results`.

Acting: `press <substr>`, `pressn <n> <substr>`, `pressexact <text>`, `click`,
`clickn`, `nav <tab>`, `pick <1-4>`, `next`, `prev`, `goto`, `gotoname`, `start`,
`code <file>`, `run`, `submitcode`, `finish`, `confirm`, `back`.

Utility: `shot [path]` (record/debug only).

Rust helper direct: `./.ugsot_fast <cmd> [--dry]`. It implements `press`, `pressn`,
`pressexact` (line 657), `list` (684), `header` (696), plus `dump quiz options radios
strip find pick next prev goto gotoname finish confirm back`.

**Verification rule, non-negotiable:** every press must be followed by `header` or
`read`, and the view must actually change. A printed `pressed …` line is not proof —
presses have succeeded while the screen stayed put.

## 5. Measured facts — trust these over any document that disagrees

1. **`./ugsot editor` is empty on web (HTML/CSS) items.** CodeMirror keeps its text
   in `AXStaticText`; the `AXTextArea` (desc "Editor content") stays empty. Verify a
   web paste with `read`, or with the Results rubric. The python editor is a
   different widget — unproven.
2. **Submit → Results prints a rubric**, not just a score: 10 checks × 10 points,
   each `n/10` plus a reason line (`nav must be in the 100px first column`). Submit
   is free and repeatable; Finish is the one-way lock (`best submit before Finish
   counts`).
3. **Three item kinds**: `mcq` (stem in `read`; options only in `radios`), `web`
   (Files panel `index.html` / `styles.css`, Live preview, Console, Reload), `code`
   (python: keep `class Solution:`/`def` verbatim, no imports, plain `input()`).
4. **Question numbering restarts per kind** — a 6-item attempt showed "QUESTION 1 OF
   5". Never infer completion from the question number; use the `n / m` counter and
   the item statuses.
5. **Attempt flavours are scored independently**: post-class; in-class
   `marked · after class` ("this after-class attempt is marked on its own — your
   in-class score stays as it was"); `practice · not graded`. Entry buttons differ:
   `Start after-class attempt` vs `Start Assessment` vs the Homework `start`.
6. **`./ugsot code` focuses the editor with a hardcoded tap at (1060,378)** — tuned
   for a ~1024x858 window. Geometry-dependent, so always verify the paste.
7. **NBSP in labels**: `To do 12` contains U+00A0. A normal-space press misses the
   fast path and the AppleScript fallback dies with
   `syntax error: Expected end of line but found unknown token (-2741)`, because the
   needle is spliced into the script unquoted. Shell workaround:
   `pressn 1 "$(printf 'To\xc2\xa0do 12')"`.
8. **Duplicate labels**: several `Start Assessment` buttons, two `My Courses` nodes.
   `list` first, then `pressn` the index you meant.
9. **Most subject-page nodes report `@(0,0) 0x0`** — coordinate taps are useless
   there; AX presses only.
10. **All nav tabs are disabled while an attempt is open** ("Exam in progress. Your
    other tabs come back when you submit"). The Homework link still exists but can
    only be inspected outside an attempt.
11. **My Courses → course → Assessments → `To do` filter** is the working entry when
    Homework is missing. Filter needs the NBSP press.
12. Semester 1 only; other semesters are locked and must not be re-checked.

## 6. File ownership — the anti-collision rule

| File / area | Owner | Everyone else |
|---|---|---|
| `ugsot` (bash front-end) | **Buffy** | propose a diff in your notes file, never edit |
| `ASSESSMENT_LOGIC_CORES.md`, `PROMPT_FOR_OTHER_AGENT.md`, `OPENCODE_HANDOFF.md` | **Buffy** | read only |
| `README.md`, `UGSOT.md`, `OVERALL_SUMMARY.md` | **OpenCode (A)** | read only |
| `fastpick.rs`, `tests/**` | **Claude (B)** | read only |
| `tools/**` | **FreePi (C)** | read only |
| `notes/opencode.md` | OpenCode | — |
| `notes/claude.md` | Claude | — |
| `notes/freepi.md` | FreePi | — |
| `PROMPT_FOR_OPENCODE.md`, `AGENT_BRIEF.md` | nobody edits | read only |

Absolute rules:

- One clone per agent, never shared:

  ```
  OpenCode  /Users/Jayesh/scripts/ugsot-harness-opencode
  Claude    /Users/Jayesh/scripts/ugsot-harness-claude
  FreePi    /Users/Jayesh/scripts/ugsot-harness-freepi
  ```

  Never edit, `git clean`, `stash` or commit in another agent's directory — and never
  in `/Users/Jayesh/scripts/ugsot-harness`, which is Buffy's live copy.
- **Branches:** `opencode/harness-docs` (A), `claude/harness-code` (B),
  `freepi/state-tools` (C). All branch from `origin/buffy/live-harness` at
  `362d607`. `main` is stale at `35f6e4c` — do not branch from it, do not merge into
  it.
- Stage only your own files. Never `.ugsot_fast`, `.ocr_bin`, `session.json`,
  `__pycache__`, or `/tmp` notes.
- No force-push. No self-merge. Never commit over another branch's unmerged work in a
  file you share — you share no file, so this should never fire; if it does, stop and
  tell Jayesh.
- Need a change in someone else's file? Write the exact diff in
  `notes/<you>.md` and flag it in your report. Do not implement it.
- Read-only app access is allowed (`read`, `header`, `list`, `find`, `shot`). **Never
  press, pick, start, finish, confirm, or type into the app** — Buffy is driving it
  and may be mid-assessment. If one of your commands would press, use `--dry`.
- `fastpick.rs` is frozen to Claude (Buffy will not touch it). If the build breaks,
  Claude owns the fix; OpenCode documents current behaviour and marks anything it
  cannot check as UNVERIFIED.

## 7. Lane A — OpenCode: make the documentation true

**Goal:** after your branch merges, a stranger can read `README.md` and operate this
harness without discovering a lie.

1. Rebase: `git fetch origin && git rebase origin/buffy/live-harness` (362d607). If
   you edited `ugsot`, drop it first: `git checkout -- ugsot`.
2. `README.md` must contain: what the project is (§1), architecture (§2), setup,
   permissions, the full command table (§4) **including** `pressn`, `pressexact`,
   `list`, `header`, `find`, `radios`, `nav`, `clickn`, `shot`; the verification
   rule; the standard loop as commands (`focus` → `list` → `pressn` → `header`/`read`
   → repeat); and the AX toggle as the reason it works.
3. Replace any stale "KNOWN LIMIT" text with measured behaviour: toggle false→true,
   137 → 396 nodes, `focus` is the recovery, do **not** tell users to re-enter an
   assessment.
4. Cover the §5 facts your docs are missing — minimum: editor limitation (1), rubric
   (2), three item kinds (3), per-kind numbering (4), attempt flavours (5), hardcoded
   tap (6), NBSP (7). Use the exact wording; do not soften it.
5. Delete any instruction telling an agent to screenshot or OCR for navigation.
   `shot`/OCR is fallback only, and say why (geometry `0x0`, or the web editor).
6. `UGSOT.md` and `OVERALL_SUMMARY.md`: same facts, no contradictions with
   `README.md`. If two files disagree, `README.md` wins and the other is fixed.
7. **Done when:** every command in `./ugsot` usage output appears in the table; every
   §5 fact appears at least once; you can point at the command output proving each
   claim, or mark it UNVERIFIED with the reason. Commit on `opencode/harness-docs`,
   push, report.

## 8. Lane B — Claude: make the matcher survive real labels

**Goal:** an agent can press any label the app actually shows — NBSP and apostrophes
included — without relying on the shell `printf` workaround.

1. Rebase onto `origin/buffy/live-harness` (362d607). You own `fastpick.rs`; Buffy is
   not touching it while you work.
2. Normalise **for matching only** (never for output): treat U+00A0 as a space,
   collapse whitespace runs, otherwise match case-sensitively. Apply consistently
   across `press`, `pressn`, `pressexact`, `list`, `find` so they agree on what
   matches. Keep printed `title`/`desc` verbatim — the agent's decisions depend on
   the raw text.
3. Keep the visited-set walk, the `MAX_NODES`/`MAX_DEPTH` bounds, the
   `AXEnhancedUserInterface` call, and `--dry` semantics (dry never presses).
4. Add `tests/offline_check.sh` (+ fixtures) that runs **with the app closed**: usage
   error when the needle is missing; `--dry` prints a DRY line and exits 0 on a
   match; non-zero plus "not found" on a miss; NBSP needle and space needle match the
   same input; no press path taken when `--dry` is set. One PASS/FAIL line per check,
   non-zero exit on any FAIL.
5. Build stays green: `./build.sh` (or the pinned `SDKROOT` rustc line) after every
   Rust edit; `bash -n ugsot` must still pass untouched.
6. Write `notes/claude.md` with: the exact `ugsot` diff that would quote the
   AppleScript needle (the `-2741` bug, §5.7), and the node counts you measure. Do
   not apply the `ugsot` diff.
7. **Done when:** `./build.sh` green, `tests/offline_check.sh` green with the app
   closed, NBSP matching demonstrated with `--dry` against a real label if the app is
   available, notes written. Commit on `claude/harness-code`, push, report.

## 9. Lane C — FreePi: turn the page text into a model

**Goal:** anything that drives this app needs to know *what screen it is on* without
re-parsing prose by hand. Build that layer, read-only.

1. Rebase onto `origin/buffy/live-harness` (362d607). Create `tools/`; you own it.
2. Write `tools/state.py` — standard library only, Python 3, no third-party packages,
   no imports outside stdlib — that shells out to the read-only commands and prints
   one JSON object describing the current screen:

   ```json
   {"screen": "course-assessments|course-lectures|course-content|grid|attempt|rubric|unknown",
    "attempt": {"kind": "in-class-after-class|post-class|practice|unknown",
                "items_total": 6, "items_done": 0, "question": {"n": 1, "of": 5, "kind": "mcq"},
                "item_kinds": {"mcq": 5, "web": 1}},
    "options": [{"letter": "A", "text": "Float"}],
    "rubric": [{"check": "nav must be in the 100px first column", "score": 0, "max": 10}],
    "evidence": {"read_lines": 117, "radios": 4}}
   ```

   It must classify from `read` + `radios` + `list` output only — no guessing, no
   printing of anything it did not observe. Unknown is a valid, honest answer.
3. `--verify` mode: assert invariants and exit non-zero on violation — e.g. an
   attempt with `items_total > 0` must show either a question number or an item list;
   a rubric's `max` values must sum to 100 when the score line says `/100`; MCQ
   options must be lettered A–D contiguously.
4. Fixtures: save real `read`/`radios`/`list` captures under `tools/fixtures/` (the
   My Courses grid, a course assessment list, an MCQ attempt, a web item, a results
   rubric) and parse those in tests so the tool is testable with the app closed.
   Redact nothing structural; strip any personal names if present.
5. Add `tools/selftest.sh` that runs `state.py` over every fixture and prints
   PASS/FAIL per fixture, non-zero exit on failure.
6. Document your schema in `tools/README.md`: field meanings, how each screen is
   detected, and what is deliberately not modelled. Do not edit the root `README.md`
   (that is Lane A's).
7. **Done when:** `python3 tools/state.py` works against the live app read-only and
   against fixtures; `tools/selftest.sh` green with the app closed; schema documented;
   at least one live capture showing a correct classification, and any screen you
   could not classify listed honestly as unknown with the reason. Commit on
   `freepi/state-tools`, push, report.

## 10. Merge protocol (all lanes)

1. Push your own branch only. Never `main`.
2. Jayesh approves the merge; Buffy merges on his word. You never merge, not even
   your own branch.
3. After merge everyone re-syncs: `git fetch && git switch main && git pull`, then
   `bash -n ugsot && ./ugsot header`. Empty header → `./ugsot focus` and check again
   before concluding anything is broken.
4. Merged milestones get tagged (`v0.2`, `v0.3`, …) so versions are recoverable.

## 11. Reporting format

Lead with what you verified — command plus verbatim output. Then what you changed
(paths). Then what is blocked, unverified, or needs Buffy/Jayesh. Never report a
press, pick, score or file state you did not observe. If the app was mid-attempt and
you could not test something, say so plainly and mark it UNVERIFIED rather than
guessing.
