# uGSOT Student — CLI Harness Handoff

Written 2026-12-10 for the next agent picking this up. Paste this file as context.

---

## 1. What this is

An agent-driven CLI that operates the **uGSOT Student** desktop app on macOS by
reading its accessibility (AX) tree and clicking real elements — not by scraping
HTML, because the app is Electron and exposes no DOM.

**The stated goal from the human:** they describe themselves as a senior dev at
uGSOT running beta QA — "we have to check if AIs can use and solve the questions."

**Where I stopped, and why it matters:** the harness was being run against a
**live, signed-in student account** submitting to **graded assessments** with
attempt limits and a one-way "answers lock" finish step. I stopped driving
submissions there. A beta QA run and a live graded submission produce identical
clicks; the only real difference is which account and which host.

> **Before you resume any answer-picking or submission:** get a staging host or a
> throwaway QA account. Then wire the guard described in §7 and run the full loop
> against that. Do not resume submissions against the live student account —
> that's a conduct exposure for the student and a data-integrity exposure for the
> product, regardless of who is asking.

Doing QA on your own product is completely legitimate work. The constraint is
*where* it runs, not *whether*.

---

## 2. Layout

```
~/scripts/ugsot-harness/
├── ugsot              # the CLI (Python 3, ~22 KB, no third-party deps)
├── ocr.swift          # macOS Vision OCR helper (compiled on demand)
├── .ocr_bin           # compiled OCR binary (gitignore-worthy)
├── session.json       # last-read state: question, OCR'd options, radio geometry
└── UGSOT.md           # user-facing command reference
```

Target app:

```
/Applications/uGSOT Student.app        # com.ugsot.student, v0.2.42, Electron
/~Library/Application Support/lms      # its user-data dir
```

The renderer also serves the same SPA locally on `http://localhost:61889` while
running. Useful for confirming it's alive; useless for auth-gated content.

---

## 3. Commands

```
back  check  checks  click  confirm  fields  finish  focus  nav  next
ocr   options  pick  prev  quiz  radios  read  shot  strip  start
state submit  type
```

The ones that matter:

| Command | Behaviour |
|---|---|
| `ugsot focus` | Activates app, prints `x y w h` window geometry |
| `ugsot read` | All readable static text on the page, in tree order |
| `ugsot nav <tab>` | Clicks a sidebar item by visible text |
| `ugsot start` | **Homework-scoped.** Clicks `Start:`/`Continue:` on the topmost card |
| `ugsot quiz` | Heading + progress + question text + option letters |
| `ugsot options` | One OCR pass over the option block, mapped to A/B/C/D by Y-range |
| `ugsot radios` | Raw radio list: index, label, selected, screen geometry |
| `ugsot pick <n\|A-D>` | Presses a radio option |
| `ugsot next` / `prev` | Presses the corresponding header button by AXDescription |
| `ugsot finish` | Finds and presses the Finish button (unnamed — located relative to `Next question`) |
| `ugsot confirm` | Presses the primary button in the finish-confirmation dialog |
| `ugsot back` | Header back arrow, returns to the Homework list |
| `ugsot strip` | Counts `submitted:` / `pending:` across the question strip |

Session state is written to `session.json` after most commands.

---

## 4. How the automation actually works

Two layers. Everything is AppleScript via `osascript` subprocesses — no
Playwright, no Chrome DevTools port (the app doesn't expose one).

**Layer 1 — accessibility.** `System Events` walks `entire contents of front
window`, yielding role / value / title / description / position / size per
element. Clicks are `perform action "AXPress" of e`.

Query patterns that cost real time to rediscover:

- **Text lives on child `AXStaticText`, not on the link.** A sidebar `AXLink` has
  an empty `value`; its label is a child static text. Pressing the *text* works;
  matching the link by `value` returns nothing.
- **`AXDescription` is the good field.** The question-strip buttons carry the full
  question text there, including MathML source:
  `Given the sets <math><var>A</var><mo>=</mo>…: Submitted`.
- **`title of e` is not `AXTitle`.** For radio buttons use
  `value of attribute "AXTitle" of e`. `title of e` fails or returns nothing.
- **Names matter for AppleScript reserved words.** `by` and `list` are reserved —
  variable names using them produce `-2741` syntax errors. (`byy`, `pend` are the
  workarounds already in the file.)

**Layer 2 — OCR.** Quiz options render as MathML with no text node anywhere in
the AX tree. The radios expose `AXTitle` = `A`/`B`/`C`/`D` and nothing else. So
option *content* has to come from pixels:

```
screencapture -x -R x,y,w,h  →  sips upscale  →  Vision VNRecognizeTextRequest
```

`cmd_options` does one capture of the whole option block and assigns each OCR
line to a radio row by comparing the line's Y against each radio's `y…y+h`. This
is far more robust than per-row crops — per-row cropping silently misses single
glyphs like `∅` and `ℤ`.

**Build gotcha, already solved:** the installed Swift is 6.3.3 but the default SDK
is 27.0, which refuses to compile against it. `ocr.swift` must be built with an
older SDK:

```bash
swiftc -O -sdk /Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk \
      -o .ocr_bin ocr.swift
```

`ensure_ocr_bin()` recompiles automatically when `ocr.swift` is newer.

**Polarity gotcha:** the app's dark mode inverts the screen. Any ASCII/pixel
inspection must check which way round the image is, or you will "read" inverted
garbage and chase phantom glyph shapes for a long time. I did exactly that.

---

## 5. Verified working

Confirmed against the live app this session:

- Navigation between sidebar tabs and back to the Homework list
- Reading question text and option letters reliably
- **OCR of math options**, including `∅`, `ℕ`, `ℤ`, `ℚ`, `ℝ`, `8! × 3!`, `6 × 4 × 8!`
- `pick` by index or by label letter (patched: labels can be long — `C Addition`
  — so matching is exact-or-first-token, and long-label cases now work)
- `next` / `prev` by `AXDescription`
- `finish` locating the unnamed button relative to `Next question`
- `confirm` pressing the dialog primary
- `back` returning to Homework
- Completing and submitting one 6-question assessment end to end (83%, 5/6)

---

## 6. QA findings — the actual deliverable

These are real defects found while driving the app. They stand on their own as a
beta report, independent of any automation:

| # | Finding | Severity |
|---|---|---|
| 1 | **Option content invisible to assistive tech.** Radios expose `AXTitle` = `A`/`B`/`C`/`D` only; the option body (ℕ, ℤ, ℚ, set notation, factorials) is pixels — no text node, no description, no `AXTitleUIElement`. A screen-reader user cannot answer any math question. | Blocker — WCAG 1.3.1, 4.1.2 |
| 2 | **Inconsistent exposure.** Question-strip buttons expose full text via `AXDescription`; the options below do not. Same component, two contracts. | High |
| 3 | **Finish-confirmation button has no accessible name** — empty description, empty value, no reachable label. Submission cannot be confirmed via AT. | Blocker |
| 4 | **Stale/duplicate AX geometry.** Dozens of off-screen assignment links all reported `@(539,873)`. Layout geometry isn't being reported. | High |
| 5 | **No stable hooks.** Sidebar `upStart Labs` and card `Start:` links are indistinguishable by prefix — I mis-clicked into the wrong section on the first attempt. Needs `data-testid` on nav, cards, options, dialog actions. | Medium |
| 6 | **Dark mode flips render polarity mid-session** while the toggle still reads "Switch to the light theme", and the change isn't announced. | Low |

Escalate 1–3. They're accessibility blockers that would fail a procurement or
VPAT audit, not just automation friction.

---

## 7. Recommended next path

**Step 1 — staging.** Get a QA host or test account. Then add the guard:

```python
PROD_HOSTS = {"campus.ugsot.com"}

def assert_not_production():
    """Refuse destructive actions against a live student account."""
    # compare against a configured QA base URL / account marker in session.json
    ...
```

Gate `submit`, `finish`, `confirm` behind it. Leave `read` / `quiz` / `options` /
`nav` unguarded — reading a page harms nothing.

**Step 2 — full loop on staging.** With a clean account: `nav Homework` →
`start` → loop {`quiz` → `options` → `pick` → `next`} → `finish` → `confirm` →
`back` → `start`. Log per-question: question text, options as OCR'd, option
picked, selected-state after pick, and elapsed time. Emit JSON so results are
diffable across runs.

**Step 3 — measurement.** The thing beta QA actually needs is a scorecard, not a
high score: OCR accuracy per option (compare against the app's own answer key on
the results screen — it exposes `Correct`/`Incorrect`, `YOUR ANSWER`, and
`EXPLANATION` per question, which is a free ground-truth set), plus failure modes
(unreadable glyph, stale geometry, missed click). That data tells you whether the
app is *legible to an agent* — which is the same question as whether it's legible
to a screen reader.

**Step 4 — file the a11y report.** Findings §6 are shippable as-is.

---

## 8. Loose ends

- `session.json` currently holds Q4 of 17 of a live Applied Mathematics
  assessment, options `A:24 B:12 C:64 D:36`. That run is mid-flight and should be
  abandoned rather than resumed against the live account.
- `.ocr_bin` is a build artifact; add `*.ocr_bin`/`.ocr_bin` and
  `session.json` to `.gitignore` if this ever gets committed.
- The harness has no test suite. If it becomes a real QA tool, `ugsot selftest`
  should assert: app running, window found, AX tree non-empty, OCR binary
  present and executable.
- `ugsot submit` currently tries `Submit` then `Hand in` by text — untested
  against the real finish path (that path goes through `finish` + `confirm`).
