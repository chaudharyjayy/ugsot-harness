# uGSOT Student — CLI Harness

Agent-native CLI for the **uGSOT Student** Electron app (`com.ugsot.student`),
installed at `/Applications/uGSOT Student.app`, UI served locally on
`http://localhost:61889`. The harness drives the **running app** through the
macOS accessibility tree (System Events) and reads math-rendered quiz options
via macOS Vision OCR. It hardcodes **no questions** — everything is read live
from the screen; the calling agent decides answers.

## Install

```bash
# already at ~/scripts/ugsot-harness/ugsot  (chmod +x done)
# OCR binary .ocr_bin is compiled from ocr.swift against MacOSX15.4.sdk
```

Requires: Screen Recording + Accessibility permission for the terminal,
Xcode CLT (for OCR recompile only).

## Commands

| Command | What it does |
|---|---|
| `ugsot focus` | Bring app to front, print window geometry `x y w h` |
| `ugsot read` | Dump all readable text on the current page (tree order) |
| `ugsot read --json` | Same, machine-readable |
| `ugsot nav <tab>` | Click a sidebar/nav item by visible text (e.g. `ugsot nav Homework`) |
| `ugsot click <text>` | Click any element whose visible text matches |
| `ugsot quiz` | Quiz status: page heading, progress (n/m), question text, option letters |
| `ugsot options` | OCR every radio option row, print `A: …, B: …` |
| `ugsot radios` | List radio options: index, label, selected state, geometry |
| `ugsot pick <A-D\|n>` | Select a radio option |
| `ugsot checks` / `ugsot check <n>` | List / toggle checkbox answers |
| `ugsot fields` / `ugsot type <text>` | List text fields / type into focused field |
| `ugsot next` / `ugsot prev` | Click Next / Previous in the quiz |
| `ugsot submit` | Click Submit / Hand in (confirm before use — it grades) |
| `ugsot shot [path]` | Screenshot the app window |
| `ugsot ocr x y w h` | OCR an arbitrary screen region |
| `ugsot state` | Print saved session state JSON |

## Standard loop for any quiz question

```bash
ugsot nav Homework          # open section
ugsot click Continue        # open the "UP NEXT" item (or click Start)
ugsot quiz                  # read question text + option letters
ugsot options               # OCR the option contents (A/B/C/D rows)
# … agent solves the question, then:
ugsot pick D                # select the correct option
ugsot next                  # go to next question; repeat quiz/options
```

`next due`, badges (`59 to submit`), and per-question layouts may differ —
always re-run `quiz` + `options` after navigating; never assume content.

## Notes / limitations

- MathML option labels are invisible to the AX tree; `options` OCRs each
  option row (3x upscale) so answers are read from pixels, not guesses.
- `submit` performs a graded action — the calling agent must confirm first.
- State (last nav, last pick, OCR results) is saved to `session.json`.
