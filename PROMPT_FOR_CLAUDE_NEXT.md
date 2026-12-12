# Claude — task 2: kill the screenshot dependency in paste verification

Your task 1 passed (16/16 checks). `main` now carries it — re-branch from `origin/main`
(`7ee2003`), not from the older `buffy/live-harness` tip you started on.

## The problem

The live solving loop still verifies a code paste by taking a screenshot and eyeballing it:
`./ugsot shot /tmp/x.png` → look at the PNG. That is the one remaining screenshot dependency,
and it cannot run unattended, cannot be diffed, and cannot be scripted in a test.

Two facts already measured live:
- `./ugsot editor` returns empty. CodeMirror 6 renders into a `contenteditable` div; the old
  code looks for `AXTextArea "Editor content"`, finds nothing useful, and gives up.
- The preview is an iframe; its text *is* exposed as AX text (the rendered result, e.g. the
  heading string), so a paste can be verified from the preview alone for most web items.

## Your job

1. **`fastpick --dump`** — print every node as `role<TAB>title<TAB>value<TAB>x,y,w,h`, read-only,
   no press. This is the instrument we lack; it is also how you prove the rest.
2. **Make `editor` actually read the code panes.** While in an assessment, walk the AX tree for
   `AXTextArea` / `AXTextField` / `AXWebArea` children with a non-empty `AXValue`, and return the
   content of the focused file tab. Try `AXValue` first; then `AXSelectedText` (no selection =
   cheaper, no keystrokes); only if both are empty, expose a `--keys` fallback that sends Cmd+A
   (never run `--keys` yourself — see rules).
3. **`fastpick verify <file>`** — compare the file you meant to paste against what the editor
   currently holds. Print one of exactly: `MATCH <path>`, `MISMATCH <path> (n differing lines)`,
   `UNREADABLE <reason>`. Exit 0 only on MATCH. Also print the preview's first line of text when
   the preview iframe exposes one, so a web item can be checked end-to-end without an image.
4. **Tests** — extend `tests/` with fixtures for: trailing-whitespace-only differences (must be
   MATCH, whitespace normalised), truncated paste (MISMATCH), CRLF file (MATCH), and an empty
   editor (UNREADABLE). `./tests/run.sh` must stay green with no app running.
5. **Docs** — `docs/AX_LAYER.md`: add a short "verifying a paste without a screenshot" section:
   the three commands, what each proves, and the exact cases where a screenshot is still the only
   evidence (say so plainly instead of claiming AX covers them).

## Rules (unchanged, plus one)

- Never run `press`, `pressn`, `pressexact`, `click`, `clickn`, `nav`, `start`, `code`, `run`,
  `submitcode`, `confirm`, or any raw AppleScript/CG tap against `uGSOT Student`.
- **Never run `--keys`, `pbcopy`, or Cmd+A/Cmd+V against the app.** A live attempt is open right
  now; a stray Cmd+V overwrites a submitted answer. I run those, you build them.
- You may run `./ugsot focus|read|header|list|find|radios|editor|shot` and `fastpick --dump`
  read-only. `shot` is allowed for *your own* before/after evidence, never as the verification
  mechanism.
- You own `fastpick.rs` and `tests/**`. Do not touch `ugsot`, `ocr.swift`, `README.md`,
  `UGSOT.md`, `OVERALL_SUMMARY.md`, `tools/**`.
- Do not delete `shot` or `ocr.swift`. The rule is "no screenshots in the normal loop", not
  "no screenshots in the repo".

## Acceptance

```
fastpick --dump                                  # prints roles/titles/values/geometry, no press
fastpick editor                                  # returns real code, not empty
fastpick verify /tmp/l18_q1.html                 # MATCH after a paste, MISMATCH when altered
./tests/run.sh                                   # green, app closed
```
Show the actual output of each in the PR. If `editor` cannot be made to work, say exactly which
node you probed, what its role/value was, and land 1, 3 and 4 anyway — a documented
`UNREADABLE` beats a silent empty string.

## Report

```
LANE: claude
DONE: ... — verified by <command/output>
MEASURED: editor empty -> <actual chars>; shot calls in loop: 1 -> 0
FILES: ...
LEFT: ...
FOUND: <issues filed>
```
