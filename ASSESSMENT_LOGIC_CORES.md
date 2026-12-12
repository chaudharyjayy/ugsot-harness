# Assessment logic cores

Derived live, 12 Dec 2026, from: My Courses → Web Essentials → Assessments tab →
`To do` filter (12 cards) → Lecture 22 in-class card → **Start after-class attempt**.

Purpose: define one normalized model covering every assessment the app can show,
so a driver is a thin loop over that model instead of per-screen special cases.

## 1. Entry points — same model, different door

| Door | How you get there | Attempt label |
|---|---|---|
| Homework card list | `./ugsot start` (top card) | `Start ->` / `Continue ->` |
| My Courses → course → Assessments | `list "Start after-class attempt"` / `"Start Assessment"` | after-class retake, or practice |
| My Courses → course → Lectures | `list "Start Assessment"` on the lecture list | self-paced |

The Homework sidebar link still exists (`AXLink desc='Homework'`), but every nav
tab is **disabled while an attempt is open** — "Exam in progress. Your other tabs
come back when you submit." So Homework contents can only be checked outside an
attempt.

Observed attempt flavours (all the same shape at the item level):

- **post-class** — "Submitted — you scored X / Y", counts toward scorecard.
- **in-class, marked · after class** — "This after-class attempt is *marked on its
  own* — your in-class score stays as it was." Independent of the original score.
- **in-class, practice · not graded** — attemptable, no scorecard effect.
- **after-class retake** — button literally says `Start after-class attempt`.

Policy strings the app prints, which the model must carry as flags:
`Saves automatically` · `Submit as often as you like until you press Finish ·
your best Submit before Finish counts` · `Tab switches and fullscreen exits are
recorded` · `Closes in 2 days`.

## 2. Item kinds (three, not two)

1. **mcq** — radio buttons, `read` shows the stem, `radios` shows options.
   Header reads `QUESTION n OF m`; `m` is the count *of that kind*, not of the
   attempt (seen: attempt 6 items, MCQ item said "QUESTION 1 OF 5" -> 1 web + 5 mcq).
2. **web** — HTML/CSS build. Files panel: `index.html`, `styles.css`
   (the statement decides where code goes: "write all your CSS in styles.css,
   do not use a `<style>` tag or style= attributes"). Has `Live preview`,
   `Console`, `Reload preview`, `Description` / `Results` / `Submits` tabs,
   `Submit`.
3. **code (python)** — the Homework-style editor task: keep `class Solution:` /
   `def` verbatim, `Run` for samples, `Submit` for samples + hidden.

Item picker: one button per item, `desc='<stem>: Not attempted'` (later
`: Attempted`/`: Submitted`). Addressing by **stem substring** is stable across
renders; index order is not.

## 3. AX control map (Web item, measured)

```
list ""                      # the full pressable surface
#38..#43  item buttons       desc='<stem>: Not attempted'
#44        "What the colours mean"      legend
#45        Mark for review (checkbox)
#46/#47    Previous question / Next question
#48        Finish assessment
#49        Submit
#50/#51/#52  Description / Results / Submits (tabs)
#53        Full screen (checkbox)      <- the app records this
#54/#55/#56  Files / index.html / styles.css
#57        Reload preview
#58        Console
```

Note: `Finish assessment` and `Submit` are *different* presses, as with the
python flow. Submit is repeatable; Finish is the one-way lock.

## 4. The thing that makes this code-able: Results is a rubric

`Submit` → `Results` prints a deterministic checklist, not prose:

```
Web Dev · 100 pts · best 0/100
Not passed
Score: 0 / 100 (0%)
SIMILARITY VS EXPECTED SOLUTION  CODE 0%
CSS is written in the external styles.css ... and .container uses display: grid
0 / 10
Write CSS only in styles.css - internal CSS (<style> tag) is not allowed
.container has grid-template-columns: 100px 1fr
0 / 10
.container must be a grid
...
All the CSS is written in styles.css (compared with the reference styles.css)
0 / 10
threshold 60% vs reference solution (styles.css)
```

So: **10 checks × 10 points**, each `label / score / reason`. That is a spec you
can read *before* solving (the reason line names the failing requirement) and a
grading signal you can iterate on after submitting. It removes the need to guess
what the checker wants, and it means the loop is: write → Submit → parse rubric →
fix the checks that are 0 → Submit again (best submit before Finish counts).

## 5. Normalized model

```json
{
  "door": "mycourses.todo | mycourses.lectures | homework",
  "course": "Web Essentials Basics 1",
  "lecture": 22,
  "title": "CSS Grid Layout",
  "kind": "in-class-after-class | in-class-practice | post-class | self-paced",
  "counts_toward_scorecard": false,
  "item_total": 6,
  "done": 0,
  "auto_save": true,
  "best_submit_before_finish": true,
  "records_tab_switch": true,
  "deadline": "Closes in 2 days",
  "items": [
    { "kind": "web", "stem": "CSS Grid Layout", "points": 100,
      "files": {"html": "index.html", "css": "styles.css"},
      "requirements": [
        {"id": "css-only",     "check": "css in styles.css, no <style>/style=", "pts": 10},
        {"id": "grid-display", "check": ".container display:grid + height 50vh + gap 12px", "pts": 10},
        {"id": "cols",         "check": "grid-template-columns: 100px 1fr", "pts": 10},
        {"id": "rows",         "check": "grid-template-rows: 60px 1fr 50px", "pts": 10},
        {"id": "header",       "check": "header grid-column 1/3, grid-row 1/2", "pts": 10},
        {"id": "nav",          "check": "nav grid-column 1/2, grid-row 2/4", "pts": 10},
        {"id": "main",         "check": "main grid-column 2/3, grid-row 2/3", "pts": 10},
        {"id": "footer",       "check": "footer grid-column 2/3, grid-row 3/4", "pts": 10},
        {"id": "colours",      "check": "#3b82f6 #10b981 #f59e0b #6366f1 + white bold", "pts": 10},
        {"id": "similarity",   "check": ">= 60% similarity vs reference", "pts": 10}
      ]},
    { "kind": "mcq", "stem": "...", "options": [{"letter": "A", "text": "Float"}],
      "answer": "D" }
  ]
}
```

## 6. Driver shape (pseudocode)

```python
def drive_attempt(a):
    for item in a["items"]:
        goto_item(item)                      # pressn 1 f"{stem}: Not attempted"
        if item["kind"] == "mcq":
            read_question()                  # read | grep -A5 QUESTION  (whole stem first)
            opts = radios()                  # A-D, NOT in read
            pick(map_letter(decide(item, opts)))
            verify_saved()                   # value flips 0->1 / n/N advances
        elif item["kind"] == "web":
            spec = read_description()        # rubric reasons ARE the spec
            css  = synth_css(spec)           # plain string template, no imports
            write("/tmp/styles.css", css)
            press("styles.css"); code("/tmp/styles.css")
            assert paste_landed()            # read shows the lines (NOT ./ugsot editor)
            press("Submit"); press("Results")
            failed = parse_rubric()          # [(label, 0/10, reason), ...]
            for attempt in range(3):
                if not failed: break
                css = patch(css, failed); code("/tmp/styles.css"); submit(); failed = parse_rubric()
        elif item["kind"] == "code":
            run_python_loop(item)            # read stmt, keep template, test locally,
                                             # code, run, submitcode, require 10/10
    finish(); confirm()
    return read_score()                      # "Score · x of y"
```

Per-kind handlers are ~20 lines each; everything above them (doors, policies,
verification, retry, score reading) is shared. That is the conversion: one model,
three handlers, one loop.

## 6b. Verified driver mechanics (12 Dec, live)

Proven end to end on three attempt shapes: a 15-MCQ post-class quiz, a 6-item
web+MCQ after-class retake, and a 1-item practice card.

1. **Entering:** `To do` filter → `list "Start"` → `pressn <n>` on either
   `"Start after-class attempt"` (marked cards) or `"Start Assessment"` (practice
   cards). The two labels have separate index sequences; list the label you mean.
2. **Counter `n / m` counts submitted items, not answered ones.** Finishing with
   unsubmitted MCQs scores them 0. A 6-item attempt where only the web item was
   submitted ended at 0.9 / 6 (15%).
3. **MCQ:** `read` for the stem, `radios` for options, then **press the option by
   its text** (`press "C Using multiple"`) and verify its `value` flips 0 → 1.
   `pick <n>` is off by one on attempt pages because the first radio is the
   `Attempt Close Attempt` button, not an answer.
4. **Web:** Description tab (verify: `read` gains `Problem`) → `styles.css` →
   `./ugsot code /tmp/x.css` → **`pressexact "Submit"`** → wait ~8s → Results.
   `press "Submit"` matches the item button (`CSS Grid Layout: Submitted`) first
   and does nothing visible. Grading is async and only registers from the
   Description tab with the file selected.
5. **Finish button label varies**: `Finish assessment` (multi-item web/MCQ) vs
   `Finish` (single-item practice). The confirm dialog then offers
   `Finish anyway` (when items are unsubmitted) or a second `Finish` button
   (when `Every question is answered.`). `./ugsot confirm` finds neither.
6. **A lecture video page suspends the AX tree** (COUNT 1, `AXHelpTag`). Pressing
   `Escape` restores it (426 nodes). `ensure_ax` alone does not recover that one.
7. **CodeMirror verification is unreliable**: it exposes only the *visible* lines,
   and the problem description contains the same tokens (`box-sizing`,
   `border-radius`, `grid-column: 1 / 3;`). Grepping `read` can look like success
   when the paste never landed. Verify with a screenshot or the rubric score.

## 7. Gotchas that will silently break a naive driver

1. **`./ugsot editor` is empty on web items.** CodeMirror renders lines as
   `AXStaticText`, and the `AXTextArea` (desc "Editor content") keeps an empty
   value. Verified: pasted `* { box-sizing: border-box; }` -> `read`/dump shows
   `box-sizing: border-box`, `editor` returns 0 bytes. Verify with `read`, or with
   the Results rubric. Do not trust `editor` here.
2. **Paste is a hardcoded click.** `./ugsot code` taps (1060,378) before pasting.
   It happened to land here (window 1071x858 @399,33) but it is geometry, not
   semantics — always verify the paste.
3. **`read` never contains MCQ options** — `radios` does.
4. **Question numbering restarts per kind** (web + 5 mcq => "QUESTION 1 OF 5").
   Never derive "am I done" from the question number; use the attempt counter
   `n / m` and the item statuses.
5. **Submit != Finish.** Submit is free and repeatable; Finish locks it. The best
   submit before Finish is what counts.
6. **In-class after-class retakes are scored separately** — finishing one cannot
   damage the in-class score, which is what makes retaking a low score safe.
7. **Tab switches are recorded** — a driver should not click through other tabs
   mid-attempt "just to look"; read the attempt, not the app.
8. **NBSP in filter labels**: `To do 12` needs `pressn 1 "$(printf 'To\xc2\xa0do 12')"`;
   normal-space press fails the fast path and the AppleScript fallback dies (-2741).

## 8. Still unverified

- Whether a **practice · not graded** card can be re-attempted freely (assumed yes).
- Whether **python `code` items** expose the editor through `./ugsot editor`
  (web items do not; the python editor is a different widget — likely works, unproven).
- Homework tab contents while no attempt is open (nav is locked during an attempt).
- Whether the rubric on a python item is equally explicit (Run/Submit give counts,
  not a checklist).
