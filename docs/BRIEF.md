# uGSOT harness brief

The Rust CLI handles Student command routing, accessibility reads, navigation,
and editor selection. The existing `./ugsot` entry point starts the CLI.
The legacy AppleScript subset remains available for compatibility. Vision OCR
uses Swift. Python handles the optional screen classifier.

## What changed

- The native path batches role, title, description, value and children in one
  request per node. Read-only commands can omit geometry.
- `./ugsot question --json` reads a foreground Student practice question using
  tree depth, heading and footer boundaries. It separates radio buttons from
  checkboxes, preserves selection states and collects diagram and math labels.
  Missing descriptions and uncertain labels are flagged for review.
- The reader uses public macOS accessibility text. It does not contact a
  private backend, capture the screen or press a control. The separate Exam
  application supports status checks only.
- Twelve old agent prompts and handoffs were removed from the tracked files.
  The working guide is now [the command reference](../UGSOT.md).

## Branch comparison

The starting point was GitHub `main` at `d0781ad`. Local `main` was two commits
behind. These are the branch tips before consolidation.

| Branch | Local | GitHub | Comparison with GitHub main |
| --- | --- | --- | --- |
| main | 69b85fd | d0781ad | Latest merged tree includes the web improvements |
| buffy/live-harness | c4d40b4 | c4d40b4 | 12 commits behind, retained for FreeBuff |
| codex/ugsot-accessibility-recovery | ceffba3 | ceffba3 | Identical files to main |
| codex/ugsot-accessibility | 69b85fd | — | Ancestor of main |
| claude/harness-code | 3bf18ab | 77e71f8 | All distinct commits have equivalent patches on main |
| freepi/state-tools | ce6f0f3 | ce6f0f3 | Classifier already merged |
| opencode/harness-docs | 1a680a7 | 079b04c | Documentation revisions only. Command references refreshed against the Rust CLI |
| harness-docs | 5365dd4 | — | Ancestor of main |
| ugsot-harness-opencode | 16b1fcc | — | Ancestor of main |

Codex owns `main`. FreeBuff works independently on `buffy/live-harness` in a
separate checkout. Both start at the same tested revision. Review FreeBuff
changes before integration.

The original tips were saved in a verified local Git bundle. PRs #1–3 were
closed after comparison. PR #4 was already merged into main.

## Verification

Run `./build.sh`, `./tests/offline_check.sh` and `bash tools/selftest.sh`.
The migration and reader passed 49 Rust tests, CLI argument and dry-run
checks, and 11 classifier fixtures. Nine paired `brief --json` reads during
the CLI migration on the same Student page returned matching JSON. Median
elapsed time fell from 449 ms to 361 ms on that run. The measurement
includes startup and varies with app load.

The live checks covered text reads, status, focus and dry-run target selection.
Question parsing used offline fixtures and synthetic accessibility trees.
The reader still needs a live practice question for end-to-end verification.
Editor writes, submission and final confirmation were excluded from live tests.
