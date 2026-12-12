# Handoff for OpenCode — 12 Dec 2026

Paste this into OpenCode if it doesn't pick the file up automatically.

---

Buffy committed the live-harness work you were waiting on. It is **pushed**, so you
can see it now. Do not re-do it.

## Get it

```bash
cd /Users/Jayesh/scripts/ugsot-harness
git fetch origin
git log --oneline origin/buffy/live-harness -3
git diff main...origin/buffy/live-harness    # the whole change set
```

State at handoff:

- Branch: `buffy/live-harness`
- Commit: `a3265cb` — "Add AX tree rebuild, navigation commands and agent split prompt"
- `main` is unchanged at `35f6e4c`. Nothing is merged. Do not merge it yourself.
- 3 files: `ugsot` (+119/-20), `fastpick.rs` (+142), `PROMPT_FOR_OPENCODE.md` (new).

## What changed and why

1. **`ensure_ax` toggle — the actual bug fix.** Electron only exposes its renderer
   AX tree while `AXEnhancedUserInterface` is true on the *app* element (not the
   window). Setting it on a window errors; setting it when it is already true is a
   no-op and does **not** rebuild a stale subtree. That is why the My Courses grid
   kept collapsing to ~137 sidebar-only nodes while the attribute read `true`.
   Toggling `false -> true` forces the rebuild: verified live 137 -> 396 nodes and
   all 15 course buttons returned. `ensure_ax` now toggles and sleeps 1s, and runs
   in the pre-dispatch block before every AX subcommand, so `./ugsot focus` is a
   deterministic recovery from a collapsed tree.
   The old KNOWN LIMIT comment ("app-side state, do not debug by pressing; re-enter
   the assessment") was wrong and is replaced.

2. **Command-oriented wrappers.** The Rust helper already had these operations but
   they were only reachable from scripts. Now: `focus`, `read`, `nav`, `click`,
   `clickn`, `shot`, `list`, `header`, `find`, `press`, `pressn`, `pressexact`.

3. **`PROMPT_FOR_OPENCODE.md`** — the division of work and shared-branch protocol.
   It was untracked before; now it is committed, so it can't be lost.

## What is yours to check

- **`fastpick.rs` correctness**: the helper is matched against the same attribute
  set the AppleScript fallbacks use (title / description / value). Sanity-check the
  matching order and the visited-set walk actually terminate on the grid page and on
  a subject page (1162+ nodes).
- **NBSP wart (open)**: labels like `To do 12` contain U+00A0. A normal-space
  `press` misses the fast path, and the AppleScript fallback then dies with
  `syntax error: Expected end of line but found unknown token (-2741)` because the
  needle is spliced into the script without quoting. The workaround is
  `./ugsot pressn 1 "$(printf 'To\xc2\xa0do 12')"`. Normalising NBSP -> space
  inside `fastpick.rs` (and quoting the AppleScript arg) would remove the wart.
  Not done — it touches matching semantics, which is your lane.
- **`README.md` is stale**: still documents the old KNOWN LIMIT, and has no row for
  the new commands or the standard verify loop (`press` -> `header`/`read`, a
  printed "pressed" is not proof the view changed). Docs are your lane; I did not
  touch it.
- **`.ugsot_fast` stays gitignored** deliberately — do not commit build artifacts.

## Working rules (unchanged)

- Own branch `opencode/harness-docs`. Never force-push. Never commit over another
  agent's dirty files. `main` only via a tested merge and Jayesh's word.
- Verify live, not from the printed acknowledgement: every press followed by
  `./ugsot header` or `./ugsot read`.
- Semester 1 only; other semesters are locked and not to be re-checked.
- Offline map of the My Courses tab: `/tmp/mycourses_deep.md` (178 lines, local
  machine, not in the repo). Ask Jayesh if you want it committed.

## Do not repeat

The AX collapse is fixed. If a tree looks small, run `./ugsot focus` and recount —
do not conclude "app-side state" and tell Jayesh to re-enter the assessment.
