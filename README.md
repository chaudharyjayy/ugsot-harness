# ugsot-harness

Agent-native CLI harness for the **uGSOT Student** macOS Electron app
(`com.ugsot.student`). Drives the running app through the macOS Accessibility
tree (System Events / a Rust AX helper) and reads pixel-only content (MathML
options, Homework cards) via macOS Vision OCR. Hardcodes **no questions** —
everything is read live from the screen; the calling agent decides answers.

## Requirements

- macOS with **uGSOT Student** installed (`/Applications/uGSOT Student.app`)
- Xcode Command Line Tools (`xcode-select --install`)
- Screen Recording + Accessibility permission for your terminal
  (System Settings → Privacy & Security)
- Rust (`rustup`) — only needed to build the fast helper; the harness falls
  back to AppleScript without it

## Setup on a new device

```bash
git clone https://github.com/chaudharyjayy/ugsot-harness.git
cd ugsot-harness
./build.sh          # builds .ugsot_fast (Rust) and .ocr_bin (Swift/Vision OCR)
chmod +x ugsot
```

`build.sh` picks the newest available macOS SDK; if the default SDK's linker
files are malformed, it falls back to pinning
`SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk`.

Binaries (`.ugsot_fast`, `.ocr_bin`) are **not** committed — they're rebuilt
per machine.

## Commands

| Command | What it does |
|---|---|
| `ugsot focus` | Bring app to front, print window geometry |
| `ugsot read` | Dump all readable text on the current page |
| `ugsot nav <tab>` | Click a sidebar/nav item by visible text |
| `ugsot click <text>` | Click any element whose visible text matches |
| `ugsot quiz` | Quiz status: heading, progress (n/m), question, options |
| `ugsot open-todo "Full course title"` | Open My Courses, the exact course, Assessments and the current To do filter. Waits for controls and stops on ambiguous labels. |
| `ugsot brief [--problem] [--json]` | Read page text, item status, radio labels and file buttons in one native accessibility pass. With `--problem`, trim a recognized web Description to its requirements. |
| `ugsot desc` | Full problem Description (WebDev) via AX |
| `ugsot results` | Results pane checks (WebDev) |
| `ugsot options` | OCR every radio option row (A–D) |
| `ugsot radios` | List radio options: index, label, selected, geometry |
| `ugsot pick <1-4>` | Select a radio option |
| `ugsot strip` | Question-strip status (not attempted / submitted) |
| `ugsot goto <n>` / `gotoname <name>` | Jump to question n / named section |
| `ugsot next` / `prev` | Next / Previous question |
| `ugsot start` | Start the top Homework card (Start → / Continue →) |
| `ugsot finish` | Press "Finish assessment" |
| `ugsot confirm` | Press the exact `Finish` button in the dialog |
| `ugsot back` | Press `Back` on the results screen |
| `ugsot code <file>` | Paste a solution into the coding editor |
| `ugsot run` / `submitcode` | Run / submit coding answer |
| `ugsot editor` | Read editor contents |
| `ugsot web <html> <css>` / `webinline <file>` | Paste WebDev files |
| `ugsot webpaste <file>` | Replace the focused web editor selection after Select All. Select the intended file tab and click in its editor first. `webpaste --check` verifies focus without editing. |
| `ugsot shot [path]` | Screenshot the app window |
| `ugsot state` | Print saved session state |

## Standard loop

```bash
ugsot nav Homework
ugsot start                 # or click the card manually, then verify
ugsot quiz                  # read question + progress
ugsot options               # OCR options (MathML is AX-invisible)
# … agent solves …
ugsot pick 2                # select correct option
ugsot next                  # advance; re-read quiz + options every step
# … when all done …
ugsot finish                # dialog must say "Every question is answered."
ugsot confirm               # exact Finish button
ugsot back                  # return to Homework for the next assessment
```

Never assume content — always re-run `quiz`/`options` after navigating.

Run `./build.sh` after updating the CLI. Both `open-todo` and `brief` require the
native helper. `open-todo` stops when it detects an active attempt. After
navigation use `./ugsot brief` to check the course, filter and visible cards.
Use `./ugsot brief --problem` for a web task. It keeps the full text if the
Description boundaries are missing. Add `--json` to either brief command for
structured output. `webpaste` uses the clipboard and replaces the editable
contents of the currently focused file. Verify the file tab before pasting
and check the result in the preview.

## Fast path (Rust)

AX reads/presses (`quiz desc options radios pick next prev goto gotoname
strip finish confirm back`) go through `.ugsot_fast` (source: `fastpick.rs`)
when present — one native process, ~0.04s vs ~0.25s+ per `osascript` spawn,
with the original AppleScript kept as fallback. Force the AppleScript path
with `UGSOT_NO_FAST=1`. A press is only trusted when the helper reports a real
target; empty/`not found` output falls through to AppleScript.

**Known limit:** when the renderer AX tree collapses (front window exposes
only ~10 AX nodes), *both* paths return empty and nothing presses. That's an
app-side state, not a harness bug — recover by re-entering the assessment
(not by pressing blindly).

## Docs

- `UGSOT.md` — original command reference
- `OVERALL_SUMMARY.md` — what the harness does and how it's used
- `PROMPT_FOR_OTHER_AGENT.md` — handoff prompt for another coding agent
- `HANDOFF.md` — session notes

## Notes

- `.ugsot_fast` / `.ocr_bin` / `session.json` are gitignored build/runtime artifacts.
- `ugsot.py` and `preload.sh` are early prototypes kept for reference; the
  supported entrypoint is `./ugsot`.
