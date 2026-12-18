# uGSOT harness brief

The Rust CLI handles Student command routing, accessibility reads, navigation,
and editor selection. The existing `./ugsot` entry point starts the CLI.
The legacy AppleScript subset remains available for compatibility. Vision OCR
uses Swift. Python handles the optional screen classifier.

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

## Verification

Run `./build.sh`, `./tests/offline_check.sh` and `bash tools/selftest.sh`.
The migration passed 30 Rust tests, CLI argument and dry-run checks, and
11 classifier fixtures. Nine paired `brief --json` reads on the same Student
page returned matching JSON. Median elapsed time fell from 449 ms to 361 ms
on that run. The measurement includes startup and varies with app load.

The live checks covered text reads, status, focus and dry-run target selection.
Editor writes, submission and final confirmation still need a practice session
for end-to-end verification. Exam support reports process status only.
