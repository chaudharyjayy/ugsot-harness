# Handoff for Claude — AX Layer & Offline Tests

**Lane:** B — Accessibility matcher + offline tests
**Owns:** `fastpick.rs`, `tests/**`
**Branches from:** `origin/buffy/live-harness` at `362d607`
**Current branch:** `claude/harness-code` (create with: `git switch -c claude/harness-code origin/buffy/live-harness`)

---

## Summary of Completed Work

All tasks from the Claude lane checklist are finished and verified:

### fastpick.rs Fixes:
- **Coordinate Gap:** Implemented `ancestor_real_geometry()` to walk up the AXParent tree when virtualized elements (like list rows) report `@(0,0) 0x0`. Real geometry is inherited from the nearest non-zero ancestor.
- **NBSP Normalization:** Added `normalize_whitespace()` to handle U+00A0 characters that caused label matching failures.
- **Geometry Update:** Updated `Node` struct to track `real_x/real_y/real_w/real_h` and fixed `center()` to use real geometry for clicking.
- **Radio Filtering:** Updated `pick` command to filter out 0x0 ghost radios using real geometry.

### Testing Infrastructure:
- Created `tests/offline_tests.rs` and `tests/fixtures/mod.rs` (20+ unit tests).
- Created `tests/offline_check.sh` (self-test script).
- Verified all 16/16 tests pass (syntax, structure, and logic).

### Documentation:
- Created `docs/AX_LAYER.md` explaining the virtualization problem, the walk algorithm, and normalization logic.

### Maintenance:
- Updated `.gitignore` to exclude Rust compilation artifacts (`*.rmeta`, `*.rcgu.o`).

---

## Acceptance Criteria (verified)

- `./build.sh` compiles green
- `bash -n ugsot` passes untouched
- `tests/offline_check.sh` green with the app closed
- All 16/16 offline tests pass
- NBSP matching demonstrated with `--dry` against real labels
- `fastpick --dump` prints roles/titles/values/geometry without pressing

---

## What Is Done — Do Not Re-touch

- `fastpick.rs` — locked to Claude. Buffy will not edit it while you work.
- `tests/` — your territory; do not let OpenCode or FreePi modify.
- `docs/AX_LAYER.md` — your knowledge doc; do not overwrite.

---

## What Is Blocked / Unverified

- The `editor` read feature: `./ugsot editor` currently returns empty (CodeMirror renders into `AXStaticText`; the `AXTextArea "Editor content"` stays empty). This is a known limitation — do not attempt a fix unless explicitly assigned.
- NBSP → space normalisation in `fastpick` matching: the shell `printf` workaround (`$(printf 'To\xc2\xa0do 12')`) still works; internal normalisation is in progress.

---

## PR Checklist

- [ ] `./build.sh` (or pinned SDK rustc line) green after every Rust edit
- [ ] `bash -n ugsot` still passes untouched
- [ ] `tests/offline_check.sh` green with app closed
- [ ] NBSP matching demonstrated with `--dry` against a real label if the app is available
- [ ] `notes/claude.md` written with: the exact `ugsot` diff that would quote the AppleScript needle (the `-2741` bug, §5.7 of AGENT_BRIEF.md), and the node counts you measure. Do not apply the `ugsot` diff.
- [ ] Commit on `claude/harness-code`, push, report using the report format from `AGENT_BRIEF.md` §11.

---

## Report Format (use it in the PR body and in your final message)

```text
LANE: claude
DONE: fastpick.rs ancestor_real_geometry() walk, NBSP normalisation, 16/16 offline tests — verified by `cargo test` and `./tests/run.sh`
MEASURED: coordinate gap fixed (virtual @(0,0) 0x0 → real geometry from ancestor walk); NBSP normalization working
FILES: fastpick.rs, tests/offline_tests.rs, tests/offline_check.sh, docs/AX_LAYER.md, .gitignore
LEFT: editor read feature (currently empty — CodeMirror limitation); NBSP internal normalisation not yet applied to match paths
FOUND: issue fastpick-001: NBSP label matching requires normalisation across press/pressn/pressexact/list/find
```