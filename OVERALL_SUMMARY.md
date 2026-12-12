# uGSOT Harness — Overall Summary for Another Coding Agent

Last updated: 2026-12-11
Working directory: `/Users/Jayesh/scripts/ugsot-harness`
App: `/Applications/uGSOT Student.app` (`com.ugsot.student`, Electron, macOS)
Window: origin `445,33`, size `1025x849` points. Screencaptures are 2x pixels
(`2050x1698` for `-R445,33,1025,849`), so OCR coordinates /2 + window origin = screen points.

Goal: repeatedly take the **topmost** Homework assessment, solve every question
(coding + quiz) via the CLI harness below, verify each save/submit from live UI
state, finish, confirm, read the score, press Back, then start the next top
assessment. Stop immediately when the user says stop — do not press Back/start
the next one after a stop.

---

## 1. Harness: `./ugsot` (bash, in this directory)

Verify first: `bash -n ugsot && echo OK`

### Navigation / reading (original commands)

| Command | What it does |
|---|---|
| `./ugsot quiz` | Dumps all `AXStaticText` in front window: sidebar, title, `QUESTION n OF m`, full stem, examples, testcase pane, "Answer saved", results screen. Primary read. |
| `./ugsot options` | Lists `AXRadioButton`s as `RADIO @(x,y) title='[A ...]'`. Use for quiz options. |
| `./ugsot pick <1-4>` | AXPress the n-th radio (1=A, 2=B, 3=C, 4=D). |
| `./ugsot next` / `./ugsot prev` | AXPress "Next question" / "Previous question". **Sequential traversal with these is the reliable way to move.** |
| `./ugsot goto <n>` | AXPress n-th strip circle (1-indexed over the whole assessment). Index mapping has been unreliable in the mixed coding+quiz layout (e.g. `goto 2` landed on Q3) — prefer `next`/`prev`, re-read `QUESTION n OF m` after every move. |
| `./ugsot strip` | Strip circles: `Q1 submitted` / `Qn not-attempted`. Note: in coding sections it may report `not-attempted` even after a successful code submit — trust the `n/N` header count and per-question Solved/Unsolved + tests-passed text instead. |
| `./ugsot finish` | Presses "Finish assessment". |
| `./ugsot confirm` | Presses dialog button (accepts `Confirm` or exact `Finish`). |
| `./ugsot back` | AXPress button with exact AXTitle `Back` (results screen -> Homework). |
| `./ugsot start` | Opens topmost Homework card: AXPress by text first; fallback OCR-locates topmost `Start →`/`Continue →` (excludes "not submitted" rows), small CGEvent tap, poll ~12s, retry once. Same button flips `Start →` to `Continue →` after a midway leave — both words must be matched. |

### Coding commands (added this session)

| Command | What it does |
|---|---|
| `./ugsot code <file>` | `pbcopy < file`; activates app; clicks editor at screen `(1060,378)`; Cmd+A, Cmd+V; prints `pasted code from <file>`. |
| `./ugsot run` | AXPress `Run` button. Runs visible testcases only (2 samples). |
| `./ugsot submitcode` | AXPress `Submit` button. Runs **all** tests (samples + hidden). This is how a coding question is actually submitted. |
| `./ugsot editor` | Tries to read `AXTextArea "Editor content"` value. **Unreliable** (often empty/`no editor found` even after a successful paste — CodeMirror). Verify pastes by screenshot+OCR instead. |
| `./ugsot gotoname <title>` | BUGGY — `$2` sits inside single quotes so it never expands (`circle starting with $2 not found`). Do not rely on it; fix by passing the title via env/heredoc file if ever needed. Use `next`/`prev`. |

OCR helper: `./.ocr_bin <png>` -> lines `px,py,pw,ph<TAB>text`.
Rebuild if missing: `swiftc -O -sdk /Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk -o .ocr_bin ocr.swift`
Screenshot: `screencapture -R445,33,1025,849 /tmp/<name>.png`

---

## 2. Assessment structure (changed from MCQ-only)

Mixed assessments have **two sections**: `</> CODING` first, then `• QUIZ`.
Header shows `ASSESSMENT • <total>` and `<done>/<total>`. Totals vary — never hardcode:
seen so far 15 (8C+7Q), 11 (7C+4Q), 6 (3C+3Q), 12 (9C+3Q), 8 (4C+4Q).
Coding header reads `QUESTION n OF <coding_count>`; quiz restarts at `QUESTION 1 OF <quiz_count>`.

Per coding question after Submit, the Test Result pane shows e.g.
`10/10 tests passed`, `Samples 2/2`, `Hidden 8/8`,
"Not final: change your code and submit again until you press Finish. Your best
submit before Finish counts." So re-submitting a fixed version is safe.

---

## 3. Core loop (repeat until user stops)

```
./ugsot back            # from results screen (skip if already on Homework)
./ugsot start           # topmost Start/Continue card
./ugsot quiz            # confirm total, Q1, 0/N
loop per question:
  ./ugsot quiz          # full stem (re-read after every move; screens show "Loading..." briefly — sleep 2 and re-read if empty)
  if CODING:
     screenshot+OCR editor FIRST to see template (see §4)
     write solution to /tmp/sol_<...>.py, test locally with python3 vs all examples + edges
     ./ugsot code /tmp/sol_<...>.py ; screenshot+OCR to verify paste landed
     ./ugsot run ; sleep 4 ; grep tests passed   # visible cases must pass
     ./ugsot submitcode ; sleep 4                # runs hidden cases too
     verify: "10/10 tests passed" + Solved + header count incremented
     if <10/10: ./ugsot prev/next back, fix robustly (§5), re-paste, re-run, re-submit
  if QUIZ:
     ./ugsot options   # read A-D texts
     compute answer locally (python3) BEFORE picking
     state the LETTER, map A=1 B=2 C=3 D=4, ./ugsot pick <n>
     sleep 1; verify "Answer saved"; n/N incremented
  ./ugsot next
when all submitted:
  ./ugsot finish ; sleep 2 ; ./ugsot confirm ; sleep 3
  screenshot+OCR -> "Assessment submitted! Score • x of N"
  ./ugsot quiz | grep -i incorrect   # results screen = ground truth for misses
  ./ugsot back ; ./ugsot start ; repeat
```

Batch pick+verify+next in one terminal call per question to stay fast
(user: "quicker responses please youre getting slow").

---

## 4. Coding rules (hard-won — follow exactly)

1. **No `import sys`** (user rule: "we still didnt know abt it"). Plain `input()` only.
   Also avoid other untaught imports; `** 0.5` instead of `math.sqrt` worked fine.
2. **Check the editor template before writing anything** (screenshot + OCR grep
   `class Solution|def |write your|pass`). Two kinds exist:
   - **stdin programs**: editor is just `# write your code here`. Write a plain
     script reading inputs with `input()` in the spec's line order.
   - **function tasks**: editor pre-fills
     ```python
     class Solution:
         def max_of_three(self, a, b, c):
             # write your code here
             pass
     ```
     **Keep the existing `class`/`def` lines verbatim and only fill the body**
     (user: "now use def and use the existing code too"). Do NOT add your own
     driver/`__main__`/stdin parsing — the harness calls the entry function
     directly; a driver caused `TypeError: max_of_three() missing 3 required
     positional arguments` and 0/10.
3. **Verify the paste visually**: `./ugsot editor` lies. Screenshot + OCR-confirm
   your lines are in the editor before Run.
4. **Run -> check visible cases -> Submit -> check ALL cases.** `Run` only shows
   the 2 sample tests. `Submit` reveals total (`10/10`) and Samples/Hidden split.
   Full marks = 10/10 including hidden. Never move on from <10/10 without fixing.
5. Locally test the exact file first with `python3` against every example in the
   statement plus boundary values, before pasting.

### Worked examples (all passed 10/10)

- stdin, plain: bus capacity `n//c, n%c`; area `l*w`; eggs affordability `print(A*N<=M)`;
  chai earnings `price*cups`; burger combo `2*B+F==200`.
- **Temperature trap**: `c*9//5+32` → 9/10 (hidden fail); `round(c*9/5)+32` → 9/10;
  **`int(c*9/5+32)` → 10/10**. Truncation of the total, not floor, not round.
- Whitespace trap: `split(" ")` → 8/10; **`split()`** (collapse runs, trim ends) → 10/10.
  Spec phrase "separated by single spaces" / "one or more spaces" = use `split()`.
- No-output cases: print **nothing** (not even blank text) — perfect-square check,
  even-number check. `if cond: print(...)` with no else.
- Reverse number: strip leading zeros of reversed string; all-zero -> `0`.
- String tasks: extension = after **last** dot (`rfind`), no dot -> whole string;
  username = before **first** `@` (`find`); capitalize = first char upper, rest untouched
  (NOT `.title()`/`.capitalize()` — `heLLo` stays `HeLLo`).
- Patterns: match examples byte-for-byte locally with `diff` for N=1,2,3,5 before
  pasting (hollow diamond, hourglass, inverted pyramid, right-shifted, number pyramid).
  Mind: contiguous vs space-separated stars, leading spaces per row, no trailing spaces.
- Function tasks (keep template): max-of-three, library fine (flat rate by slab,
  NOT progressive), prime (`"Yes"`/`"No"`, n<2 -> No), distance (`**0.5`, returns float).

## 5. Hidden tests — think like the setter

Hidden inputs/expected outputs are **not visible** ("Hidden test: only whether it
passed is shown"). Make code robust to the spec's core logic, not the samples:
- Boundary inclusivity: re-read wording — "at least 40" `>=`, "strictly greater
  than 37" `>`, "strictly less than 800" `<`, "between 100 and 300 (inclusive)" `<=`.
  Test every boundary value locally (39/40, 37/38, 99/100/101, 300/301, 600/601...).
- Rounding/truncation: prefer the naive formula a beginner would write
  (`int(c*9/5+32)`), not `//` or `round()`, when output must be an integer.
- Degenerate inputs within constraints: 0, 1, negatives where allowed, equal values,
  max values (10^9 reverse, 10^4 days fine, 10^5 prime — keep loops O(sqrt n) or better).
- Input format robustness within plain-`input()` style: read exactly the lines the
  spec promises; `int(input())` per line; for strings keep the raw line.
- If Submit shows <10/10: go back (`prev`), change ONE hypothesis (boundary,
  rounding mode, whitespace handling), re-paste, re-Run, re-Submit. Best submit counts.

## 6. Quiz (MCQ) rules

- Read stem from `./ugsot quiz`, options from `./ugsot options`.
- Compute with local `python3 -c` before picking (operator precedence, `**=`, `>>`,
  late-binding lambdas `[4,4,4]`, UnboundLocalError, `x += 2*3`, etc.).
- **Letter-to-slot discipline**: say "answer is C -> pick 3" out loud in the command.
  Two known losses (13/15 run) were correct computations picked at slot 1 instead of C.
- Verify "Answer saved" after each pick; `next` to advance.
- If local computation disagrees with the slot just picked, immediately go back
  (`prev`), re-pick correct slot, verify, then advance.

## 7. Pitfalls / environment quirks

- Screens show `Loading coding question…` right after navigation: `sleep 2`, re-read.
- `./ugsot quiz` occasionally times out (60s+) on the long results screen: redirect
  to a file (`./ugsot quiz > /tmp/results.txt`) then grep the file.
- `%` in AppleScript strings and `$2` inside single-quoted `osascript -e '...'` do
  not expand — pass values via files/env or double-quoted heredocs.
- `start` tap is intermittent when Terminal is frontmost: it activates the app,
  taps, polls, retries once. If it still fails, ask user to click Start (they will).
  Do not use the user's physical mouse yourself.
- Front app sometimes switches away: `osascript -e 'tell application "uGSOT Student" to activate'`, re-screenshot.
- Screencapture can fail with `could not create image from rect` if screen locked/other app front — retry after activating.
- macOS has no GNU `timeout`; use the tool timeout instead.
- OCR garbles math/logic symbols (∧∨¬→, exponents): screenshot-inspect before picking
  formula questions; never pick from garbled OCR alone.
- Results screen lists every question Correct/Incorrect with explanation — always
  read it after Finish to learn misses before starting the next assessment.

## 8. Session history (for calibration, not required reading)

- Many MCQ-only math/logic Labs completed before this (scores 7/8, 8/8, 9/9,
  34/37, 7/10, 9/10, 9/11, 9/10, 8/9, 8/9...).
- First mixed Python assessment (15Q): 13/15 — all 8 coding 10/10; 2 quiz lost to
  slot-mapping (computed 11 and 50, picked A instead of C).
- 11Q Python: 11/11. 6Q Python: 6/6. 12Q Python: 12/12.
- 8Q Python (strings): 8/8 after fixing whitespace `split()` (was 8/10 on Q1).
- Coding CLI (`code|run|submitcode`) was added to `ugsot` this session; `gotoname` added but buggy (see §1).
- Solutions were written to `/tmp/sol_*.py` (ephemeral; recreate per question).

## 9. Style / user constraints

- Fast, batched terminal calls; minimal narration ("quicker responses please").
- No `import sys`; beginner-level Python only (`input()`, `int()`, loops, `if/elif/else`, string methods).
- Always look up **all** testcases (Run samples + Submit hidden counts) — full marks only at 10/10.
- Use the existing `def` template code for function tasks.
- "submit and stop" means: confirm submission/score, then STOP. No Back, no next start.
