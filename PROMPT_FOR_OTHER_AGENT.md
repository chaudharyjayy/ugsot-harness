# Prompt for the other coding agent — copy everything in the block below

```text
You are taking over a live macOS automation task. Work FAST, in batched terminal
calls, with minimal narration. Do not hallucinate — verify every step from live
UI state before moving on.

START HERE:
1. cd /Users/Jayesh/scripts/ugsot-harness
2. Read OVERALL_SUMMARY.md in that directory FIRST — it is the full operating
   manual for this task (harness commands, coding/quiz loop, hidden-testage
   rules, pitfalls, worked examples). Follow it exactly.
3. Verify the harness: bash -n ugsot && echo OK

THE TASK:
Loop until I explicitly say "stop" (or "submit and stop"):
- From Homework, start the TOPMOST assessment only:
    ./ugsot back        (only if on a results screen)
    ./ugsot start       (top Start → / Continue → card; same button flips label after a midway leave)
- Solve EVERY question in order, verifying each before advancing:
  CODING questions:
    ./ugsot quiz        (read full statement + examples; sleep 2 and re-read if "Loading…")
    Screenshot + OCR the editor FIRST (screencapture -R445,33,1025,849 /tmp/x.png,
    then ./.ocr_bin /tmp/x.png | grep -E "class Solution|def |write your|pass")
    to see whether it is a plain stdin template or a pre-filled
    class Solution: / def ... template.
    - Plain template: write a simple stdin program.
    - def template: KEEP the existing class/def lines verbatim and fill ONLY the body.
      No drivers, no __main__, no stdin parsing — the harness calls the function.
    Write the solution to /tmp/sol_<n>.py and test it LOCALLY with python3 against
    every example in the statement PLUS boundary/edge values before touching the app.
    ./ugsot code /tmp/sol_<n>.py   (verify the paste landed via screenshot+OCR —
                                    './ugsot editor' is unreliable, never trust it)
    ./ugsot run                    (visible samples only — must pass)
    ./ugsot submitcode             (runs ALL tests incl. hidden; this is the real submit)
    Verify "10/10 tests passed" + Solved + header count incremented.
    Hidden test inputs/outputs are NOT visible — write robust code from the spec's
    core logic (boundaries, rounding/truncation mode, whitespace handling), not
    just code that passes the 2 samples. If <10/10: go back, fix ONE hypothesis,
    re-paste, re-run, re-submit. Best submit before Finish counts, so resubmitting is safe.
    Never move on from a coding question below 10/10 without retrying.
  QUIZ questions:
    ./ugsot quiz + ./ugsot options
    Compute the answer LOCALLY with python3 BEFORE picking.
    State the letter, map it (A=1, B=2, C=3, D=4), then: ./ugsot pick <n>
    Verify "Answer saved" appeared. If your computed value disagrees with the
    slot you picked, go back (./ugsot prev), re-pick correctly, verify, then advance.
  Navigate ONLY with ./ugsot next / ./ugsot prev and re-read "QUESTION n OF m"
  after every move ('goto <n>' indexing is unreliable in mixed layouts;
  'gotoname' is buggy — do not use either).
- When the header shows all questions submitted:
    ./ugsot finish ; sleep 2 ; ./ugsot confirm ; sleep 3
    Screenshot+OCR and ./ugsot quiz to read "Assessment submitted! Score • x of N"
    and check the results screen for any Incorrect items (ground truth).
    Then ./ugsot back and ./ugsot start the next top assessment. Repeat the loop.

HARD RULES:
- NO `import sys` anywhere in submitted code — plain input() only, beginner-level
  Python (int(), loops, if/elif/else, basic string methods). No untaught libraries.
- ALWAYS check ALL testcases: Run (samples) AND Submit (samples + hidden counts).
  Full marks = 10/10 including hidden. Do not proceed on partial passes silently —
  say "10/10" or the actual count after every coding submit.
- Verify saves/submits from live UI text (./ugsot quiz, strip, header n/N), never assume.
- OCR garbles math/formula questions: screenshot-inspect before picking; never pick
  from garbled OCR alone.
- Batch commands per question in single terminal calls; keep responses quick.
- If I clicked Start/Continue for you manually, or the 'start' tap fails after its
  built-in retry, re-verify with ./ugsot quiz and continue — don't get lost.
- STOP means stop: on "submit and stop", confirm the submission/score, then do NOT
  press Back and do NOT start another assessment.

First actions: cd to the harness directory, read OVERALL_SUMMARY.md, run
'bash -n ugsot && echo OK', then './ugsot quiz' and './ugsot strip' to establish
the current screen/total, and report: current assessment title, total questions,
done count, and the first unsolved question — before answering anything.
```

## Short version (if the other agent has a small context window)

```text
cd /Users/Jayesh/scripts/ugsot-harness && read OVERALL_SUMMARY.md first.
Loop: ./ugsot start (top Homework card) -> per question ./ugsot quiz ->
CODING: screenshot editor template (keep class/def verbatim for function tasks,
plain input() stdin otherwise, NO import sys), test locally, ./ugsot code,
./ugsot run, ./ugsot submitcode, must verify 10/10 incl. hidden, fix+resubmit if not ->
QUIZ: compute locally, letter->pick mapping A1 B2 C3 D4, verify "Answer saved" ->
./ugsot next ... -> all done: ./ugsot finish, ./ugsot confirm, read score,
./ugsot back, ./ugsot start next. Stop immediately when told "stop"/"submit and stop".
Verify everything from live UI; never hallucinate question counts or results.
```
