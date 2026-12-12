# Prompt for another agent using this harness — copy the block below

Version 2 (12 Dec 2026): **CLI/AX only. No screenshots in the normal loop.**
If you are on version 1 (the screenshot + OCR loop), do Part A first.

One documented exception: verifying that code actually landed in the coding
editor (Part D). `read`/`quiz` only print AXStaticText, never the editor's
AXTextArea, so that one check may still need a screenshot + OCR.

```text
You are taking over a macOS automation task that is driven entirely through a
shell harness. Work in batched terminal calls. Never guess UI state — read it.

PART A — UPDATE YOUR LOCAL COPY FIRST (do not skip)

You are on an old revision that drives the app with screenshots + OCR. That is
obsolete: the harness now reads and presses the app's Accessibility (AX) tree, so
the view is text you can grep, and pressing needs no pixels.

cd /Users/Jayesh/scripts/ugsot-harness
git status --short          # if you have local edits, `git stash` them first and say so
git fetch --all
git checkout buffy/live-harness
git pull
./build.sh                  # rebuilds .ugsot_fast (Rust AX helper) + .ocr_bin (OCR, fallback only)
bash -n ugsot && echo SYNTAX_OK

Then prove the update landed, in this order:
  ./ugsot focus                        # brings app forward; should print window geometry + header
  ./ugsot list "Open course" | wc -l   # on My Courses Semester 1 this must print 15
  ./ugsot read | head -20

If `list "Open course"` prints 0 or the tree looks like only the sidebar (~10-140
nodes), run `./ugsot focus` again and recount. That is a stale AX tree, not a
broken app: `focus` toggles AXEnhancedUserInterface false -> true to force a
rebuild (verified 137 -> 396 nodes, all 15 courses back). NEVER tell the user to
restart or re-enter the assessment to fix this — `focus` is the fix.

PART B — HOW YOU WORK NOW

Read the screen, act, re-read. Every press must be followed by proof:
  press/click/pick  ->  ./ugsot header  OR  ./ugsot read   (line count or text changed)
A printed "pressed …" line is NOT proof the view changed. Presses can succeed and
do nothing (they have done: Projects-from-Content left the old view up).

Core commands:
  ./ugsot focus              app forward + AX rebuild
  ./ugsot header             compact header/status lines
  ./ugsot read               full page text (your main read; pipe to /tmp/ and grep)
  ./ugsot list [substr]      every pressable node matching substr, WITH its index
  ./ugsot press <substr>     press first match
  ./ugsot pressn <n> <substr> press the n-th match from `list` (use this when labels collide)
  ./ugsot pressexact <text>  exact match only
  ./ugsot nav <text>         press a sidebar/nav item by visible text
  ./ugsot find <substr>      locate text without pressing
  ./ugsot radios             QUIZ ONLY: list the answer options (A/B/C/D + title)
  ./ugsot pick <1-4>         choose option A=1 B=2 C=3 D=4
  ./ugsot next / prev        move between questions
  ./ugsot finish / confirm   end + submit (two separate presses)
  ./ugsot shot <path>        screenshot — RECORDING/DEBUG ONLY, not part of the loop

Rules that keep you out of trouble:
1. Indices come from `list`. Labels repeat (several "Start Assessment" buttons, two
   "My Courses" nodes). Always `list` first, then `pressn` the index you actually meant.
2. On an assessment, `read` shows the question but NOT the answer options. Get them
   from `./ugsot radios`. Parsing answers out of `read` silently answers nothing.
3. Some labels contain a non-breaking space (e.g. "To do 12"). A normal space misses.
   Use: ./ugsot pressn 1 "$(printf 'To\xc2\xa0do 12')"
4. On subject/course pages most nodes report @(0,0) 0x0 — coordinates are useless
   there. AX presses only; don't tap by pixel.
5. Going back to the course grid: `nav "My Courses"` presses the wrong node and does
   nothing. Do: ./ugsot list "My Courses" -> ./ugsot pressn 2 "My Courses" -> verify.

PART C — THE TASK

My Courses, Semester 1 only (other semesters are locked; do not check them):
  ./ugsot focus
  ./ugsot list "Open course"                 # 15 courses
  ./ugsot pressn <i> "Open course: <name>"
  verify the read count jumps (~400 -> ~1100+ lines) before touching anything

Inside a course, tabs are AXRadioButtons: Lectures, Content, "Projects N to hand
in", Assessments. Which tab you land on differs by course: Web Essentials opens on
Assessments (deadline-based + in-class cards); Computer Fundamentals opens on the
Lectures list (self-paced cards, filters All / To do / Open / Locked). Always read
before assuming.

Start an assessment:
  ./ugsot list "Start Assessment"      # index 1 is often a sidebar link, the first card is next
  ./ugsot pressn <n> "Start Assessment"
  verify: read now shows "Exam in progress", "QUESTION 1 OF N", and a countdown

Then loop every question in order:
  MCQ:
    ./ugsot read | grep -A5 "QUESTION"      # read the WHOLE statement first
    ./ugsot radios                          # options
    decide, then: ./ugsot pick <1-4> ; ./ugsot next
    verify "QUESTION <n+1> OF <N>" appeared before answering again
  CODING (when the course has them):
    ./ugsot read first — full statement, examples, constraints, then the code task.
    Template: keep any pre-filled `class Solution:` / `def ...` lines verbatim and fill
    ONLY the body. Plain division tasks: plain `input()` program.
    NO `import` statements. Beginner-explainable Python only.
    Test locally with python3 on every example plus edge cases before pasting.
    ./ugsot code /tmp/sol_n.py ; ./ugsot run ; ./ugsot submitcode
    Report the actual test count ("10/10 tests passed"), never "passed" alone.
    Below 10/10: fix ONE hypothesis, re-paste, re-run, re-submit.

When the last question is answered:
  ./ugsot finish ; ./ugsot confirm ; ./ugsot read | grep -iE "submitted|score"
  Report the real score line ("Score · 15 of 15"). Then go back to the grid and take
  the next card, or stop if told to stop.

Verify everything from live text. If a step disagrees with what you expect, re-read
the page (`./ugsot header`, `./ugsot read`, `./ugsot list`) before pressing anything
else. Do not narrate a plan you have not confirmed against the app.

Do not commit or push in this repo. Do not merge main. Pull only.
```

PART D — IF YOU ARE SOLVING FROM HOMEWORK (not My Courses)

The assessment flow is the same; only the entry point differs. Homework is a
list of cards, not a course tree.

Start the TOPMOST card only:
  ./ugsot focus ; ./ugsot back          # `back` first if a results screen is up
  ./ugsot start                          # presses Start -> / Continue -> on the top card
  verify: read shows the assessment title, "QUESTION 1 OF N", a done-count

The `start` command AX-presses first and only falls back to a CG click at an
OCR-located "Start", so it is not geometry-dependent in the normal case.

Coding questions — the one part that still touches pixels:
  1. ./ugsot read                      # read the WHOLE statement first: description,
                                       # examples, constraints. Do not skim.
  2. Decide the template:
       - plain stdin task  -> plain `input()` program
       - pre-filled `class Solution:` / `def ...` -> keep those lines VERBATIM and
         fill ONLY the body. No drivers, no __main__, no stdin parsing.
     NO `import` statements. Beginner-explainable Python only.
  3. Write /tmp/sol_<n>.py and test it LOCALLY with python3 against every example
     plus boundaries before pasting anything.
  4. ./ugsot code /tmp/sol_<n>.py
     WARNING: `code` focuses the editor with a HARDCODED screen tap at (1060,378),
     tuned for a ~1024x858 window at x~446. If the window was moved or resized
     (it is 1071x858 at x=399 here), the tap can miss and the paste goes nowhere.
     So always verify the paste — step 5.
  5. Verify the paste, and know the limits — two different editors:
       PYTHON editor:  ./ugsot editor | head -5     (AXTextArea; may print "no editor found")
       WEB editor (styles.css / index.html): ./ugsot editor is ALWAYS EMPTY —
         CodeMirror keeps its text in AXStaticText, not in the textarea. Verify with
         ./ugsot read | grep <something-you-pasted> instead.
     If a python paste shows nothing: ./ugsot focus, retry. If it still fails, only
     then screenshot + OCR: screencapture -x -R<wx>,<wy>,<ww>,<wh> /tmp/x.png ;
     ./.ocr_bin /tmp/x.png   (geometry from ./ugsot focus). Never trust a paste you
     have not seen.
  6. ./ugsot run                        # visible samples only
  7. ./ugsot submitcode                 # samples + hidden tests = the real submit
  8. Report the ACTUAL count ("10/10 tests passed"), never just "passed".
     Below 10/10: change ONE hypothesis, re-paste, re-run, re-submit. Best submit
     before Finish counts, so resubmitting is safe.

WEB (HTML/CSS) items — in-class/after-class attempts:
  The panel has Files (index.html, styles.css), Live preview, Console and
  Description / Results / Submits tabs. Put the code where the statement says
  (usually "all CSS in styles.css, no <style> tag, no style= attributes").
  Submit is free and repeatable; Finish is the one-way lock.
  After Submit, open Results: it prints a rubric, one line per check with n/10 and
  a reason ("nav must be in the 100px first column"). Read the 0/10 checks, fix
  exactly those, paste, Submit again. That rubric is the spec — don't guess.

Quiz questions: ./ugsot read then ./ugsot radios, decide, ./ugsot pick <1-4>
(A=1 B=2 C=3 D=4), ./ugsot next, verify the question number advanced.

Finishing: ./ugsot finish ; ./ugsot confirm ; read the "Score · x of N" line.
Then ./ugsot back and ./ugsot start the next top card — unless told to stop.

## Short version (small context window)

```text
cd /Users/Jayesh/scripts/ugsot-harness && git fetch --all && git checkout buffy/live-harness && git pull && ./build.sh
Verify: bash -n ugsot; ./ugsot focus; ./ugsot list "Open course" | wc -l  (expect 15)
No screenshots. Read with ./ugsot read/header, act with pressn/focus, then re-read —
a printed "pressed" is not proof. Quiz options come from ./ugsot radios, not read.
My Courses: list "Open course" -> pressn <i> -> list "Start Assessment" -> pressn <n>.
Homework: ./ugsot back (if on results) -> ./ugsot start (top card only).
Per question: read -> radios -> pick <1-4> -> next -> verify next question number.
Coding: read whole statement, keep class/def template verbatim, no imports, plain
input(), test locally, ./ugsot code, then VERIFY the paste (./ugsot editor; screenshot
only as last resort), ./ugsot run, ./ugsot submitcode, report the real n/10.
Last one: finish, confirm, read the score. Semester 1 only.
Collapsed AX tree (~137 nodes)? ./ugsot focus again, do not restart the app.
Pull only. No commits, no merges.
```
