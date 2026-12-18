# ugsot-harness

A foreground macOS CLI for uGSOT Student. Rust handles command dispatch,
accessibility snapshots, control selection and navigation. The command exits
after each request. You can check whether upGrad SOT Exam is open with
`./ugsot exam status --json`.

## Build and check

Install Rust, the Xcode Command Line Tools and uGSOT Student in
`/Applications`. Allow Accessibility for the terminal in macOS Privacy &
Security. Screen Recording is needed for Student screenshots and Vision OCR.

```sh
./build.sh
./ugsot --help
./tests/offline_check.sh
bash tools/selftest.sh
```

The build uses the macOS 15.4 SDK when installed and the default SDK otherwise.
It installs `ugsot-cli` beside the launcher, creates the `.ugsot_fast` compatibility
link and builds `.ocr_bin` with Swift when available. Rebuild after source updates.

## Inspect Student

```sh
./ugsot focus
./ugsot header
./ugsot brief --json
./ugsot list "Open course"
./ugsot pressexact "My Courses" --dry
```

Use a full label or check the ordered matches from `list`. A successful press
means macOS accepted the action. Verify the resulting screen with `header` or
`brief`. Student must be frontmost for actions. `--dry` previews a single
control, or the first step of a route. File commands in dry mode print their
arguments without opening a file or sending keystrokes.

## Read a practice question

Bring Student to the front with a practice question open. Run
`./ugsot question` for text or `./ugsot question --json` for structured output.
The reader takes an accessibility snapshot without fetching coordinates,
taking a screenshot, reading the clipboard or contacting a backend. It reports
the stem, ordered radio buttons and checkboxes, selection states, and available
descriptions of diagrams and formulas. Check `review` for missing information.
It leaves the controls unchanged.

## Implementation

- [fastpick.rs](fastpick.rs) connects to the Student process, selects its window,
  and batches each node's text and children into one accessibility request.
  Unsupported controls fall back to individual attribute reads.
- [cli.rs](cli.rs) parses commands, selects controls and formats responses.
- [question.rs](question.rs) identifies the question boundaries.
  [choices.rs](choices.rs) reads controls and [diagrams.rs](diagrams.rs)
  collects accessible text alternatives within those boundaries.
- [desktop.rs](desktop.rs) handles app status, window bounds, file input, scrolling
  and screenshots. The editor uses a focused AppleScript helper. The student
  Homework fallback uses Swift Vision OCR.
- [tools/state.py](tools/state.py) classifies captured screens and cites the
  matched text. See [screen detection](docs/STATE_DETECTION.md).
- `UGSOT_NO_FAST=1` selects the older AppleScript subset for compatibility.
  Dry runs require the compiled CLI. The launcher uses the same legacy subset
  if the binary is missing. A failed native action ends the request.

See the [command reference](UGSOT.md) for arguments and verification steps.
