# uGSOT Harness — Overall Summary for Another Coding Agent

Last updated: 2026-12-12
Working directory: `/Users/Jayesh/scripts/ugsot-harness`
App: `/Applications/uGSOT Student.app` (`com.ugsot.student`, Electron, macOS)
Window: origin `445,33`, size `1025x849` points. Screencaptures are 2x pixels
(`2050x1698` for `-R445,33,1025,849`), so OCR coordinates /2 + window origin = screen points.

Goal: repeatedly take the **topmost** Homework assessment, solve every question
(coding + quiz) via the CLI harness below, verify each save/submit from live UI
state, finish, confirm, read the score, press Back, then start the next top
assessment. Stop immediately when the user says stop — do not press Back/start
the next one after a stop.

---

## 1. Harness: `./ugsot` (bash, in this directory)

Verify first: `bash -n ugsot && echo OK`

### Navigation / reading (whole-app commands — always available)

| Command | What it does |
|---|---|
| `./ugsot focus` | Bring app to front, print window geometry `x y w h` — **deterministic recovery** (toggles `AXEnhancedUserInterface` false→true, restores full AX tree) |
| `./ugsot read` | Dump all readable text on the current page (tree order) |
| `./ugsot read --json` | Same, machine-readable |
| `./ugsot nav <tab>` | Click a sidebar/nav item by visible text (e.g. `./ugsot nav Homework`) |
| `./ugsot click <text>` | Click any element whose visible text matches (first match) |
| `./ugsot clickn <n> <text>` | Click the n-th match for `<text>` (1-indexed) |
| `./ugsot press <text>` | AXPress by visible text (Accessibility press, works on 0x0 geometry) |
| `./ugsot pressn <n> <text>` | AXPress the n-th match for `<text>` |
| `./ugsot pressexact <text>` | AXPress exact AXTitle match (no substring) |
| `./ugsot list [s]` | List all AX nodes with geometry; optionally filter by substring `s` |
| `./ugsot find <text>` | Find AX nodes by text (exact + substring), show index/geometry |
| `./ugsot header` | Print assessment header: `ASSESSMENT • <total>` + `<done>/<total>` |
| `./ugsot shot [path]` | Screenshot the app window (default: `/tmp/ugsot_shot.png`) |

### Assessment commands (inside assessment)

| Command | What it does |
|---|---|
| `./ugsot desc` | Full problem Description (WebDev) via AX |
| `./ugsot results` | Results pane checks (WebDev) |
| `./ugsot options` | OCR every radio option row (A–D) |
| `./ugsot radios` | List radio options: index, label, selected, geometry |
| `./ugsot pick <1-4>` | Select a radio option (1=A, 2=B, 3=C, 4=D) |
| `./ugsot strip` | Question-strip status (not attempted / submitted) |
| `./ugsot goto <n>` | Jump to question n (strip index, 1-indexed) |
| `./ugsot gotoname <title>` | Jump to section by exact title (e.g. `</> CODING`, `• QUIZ`) |
| `./ugsot next` / `./ugsot prev` | Next / Previous question |
| `./ugsot start` | Start the top Homework card (Start → / Continue →) |
| `./ugsot finish` | Press "Finish assessment" |
| `./ugsot confirm` | Press the exact `Finish` button in the dialog |
| `./ugsot back` | Press `Back` on the results screen |

### Coding / WebDev commands (inside assessment)

| Command | What it does |
|---|---|
| `./ugsot code <file>` | Paste a solution into the coding editor (pbcopy + Cmd+A + Cmd+V) |
| `./ugsot run` | AXPress `Run` button (visible sample tests only) |
| `./ugsot submitcode` | AXPress `Submit` button (runs ALL tests: samples + hidden) |
| `./ugsot editor` | Read editor contents (unreliable — verify by screenshot+OCR) |
| `./ugsot web <html> <css>` | Paste WebDev files (separate HTML + CSS) |
| `./ugsot webinline <file>` | Paste single WebDev file |

### Rust-only direct commands (same names, dry-run safe)

| Command | What it does |
|---|---|
| `./.ugsot_fast <cmd> [--dry]` | Direct Rust helper; `--dry` prints what would be pressed without pressing |

---

## 2. Fast Rust helper: `./.ugsot_fast`

Compiled from `fastpick.rs` via `./build.sh` (or `rustc --edition 2021 fastpick.rs -o .ugsot_fast` with `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk`).

- **Same command names** as the bash layer for `quiz desc options radios pick next prev goto gotoname strip finish confirm back` — one native process, ~0.04s vs ~0.25s+ per `osascript` spawn.
- **AppleScript fallback:** `UGSOT_NO_FAST=1` forces the original AppleScript path.
- **Trust rule:** A press is only trusted when the helper reports a real target; empty/`not found` output falls through to AppleScript.
- **Dry-run:** `./.ugsot_fast press Homework --dry` prints what would be pressed without pressing.

---

## 3. Standard loop (command-verified, no screenshot-reading for navigation)

```bash
./ugsot nav Homework
./ugsot start                 # or click the card manually, then verify
./ugsot quiz                  # read question + progress
./ugsot options               # OCR options (MathML is AX-invisible)
# … agent solves …
./ugsot pick 2                # select correct option
./ugsot header                # verify answer saved + strip increment
./ugsot strip                 # verify question strip updated
./ugsot next                  # advance; re-read quiz + options every step
# … when all done …
./ugsot finish                # dialog must say "Every question is answered."
./ugsot confirm               # exact Finish button
./ugsot back                  # return to Homework for the next assessment
```

**Critical:** After every `pick`/`next`/`prev`/`goto`, verify with `./ugsot header` + `./ugsot strip`. Never assume content — always re-run `quiz`/`options` after navigating. OCR is fallback **only** when AX geometry is `0x0` and a tap is unavoidable. No screenshot-reading for navigation decisions.

---

## 4. OCR fallback (Vision, for MathML options + 0x0 geometry)

- `./.ocr_bin` (Swift, compiled from `ocr.swift`) takes a screenshot, upscales 3x, runs macOS Vision OCR, returns JSON with text + bounding boxes.
- Used by `./ugsot options` (MathML options are AX-invisible) and as a last resort when an element *must* be tapped but AX geometry is `0x0`.
- **Never** use OCR for navigation (finding cards, clicking nav, pressing buttons). AX text + `press`/`pressn`/`click`/`clickn` is the source of truth.

---

## 5. Question types & agent tactics

| Type | Agent reads | Agent writes | Verification |
|---|---|---|---|
| Quiz (radio) | `quiz`, `options` (OCR) | `pick 1-4` | `header` shows "Answer saved", `strip` increments |
| Python coding | `desc` (problem text) | `code <file>` (pbcopy+paste) | `run` (sample tests) → `submitcode` (ALL tests) → `header` score |
| WebDev | `desc` + `results` | `web <html> <css>` or `webinline <file>` | `results` pane checks |
| Linux Lab | `desc` | Terminal typing via `code`/`editor` | `run` checker (no sudo) |

---

## 6. Known limits (verified 2026-12-12)

1. **AXEnhanced requirement:** Electron only builds its renderer Accessibility tree when the **app element** (not window) has `AXEnhancedUserInterface=true`. Without it the AX tree collapses to ~10 nodes and every CLI command returns empty. The fix is in: `fastpick.rs` sets it via `AXUIElementSetAttributeValue` on every run (with a ≤10-node retry), and bash `ensure_ax()` does the same for AppleScript paths. **Never remove either.**

2. **Visited-set walk:** After Enhanced is on, the app element lists itself as its own AXChild. `fastpick.rs` `walk()` uses a `HashSet<usize>` visited set — **do not remove it** or the walk loops to 11k+ nodes.

3. **`start` danger on skipped assessments:** When skipped assessments show `Continue →` cards, the AXPress-by-text path can reopen a skipped drag-drop assessment. That assessment stays **SKIPPED forever**. Never "improve" `start` to blindly AXPress the first Start/Continue.

4. **Duplicate labels:** Multiple elements share the same visible text (e.g. two "My Courses" links: sidebar + in-page "Go to My Courses"). First-match `press`/`click` can silently no-op. **Index with `./ugsot list <text>`, act with `pressn`/`clickn`, then verify with `./ugsot header`.**

5. **Zero geometry nodes:** Many AX nodes report `@(0,0) 0x0` — AXPress by text works, coordinate taps do not. **Do not add coordinate-tap fallbacks for those.**

6. **Linux Lab VMs:** No `sudo` (already root). Checker `verifyCommands` may fail on untracked VM helper files (e.g. `.lesshst`) — fix is `echo .lesshst >> .git/info/exclude` inside the VM, never committing the helper.

7. **Practice/submit POSTs:** NOT in the Electron cache; GET task payloads are cachable. Do not invent a cache-based submit path.

8. **Build SDK requirement:** `rustc` must use `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk` (the default SDK's `.tbd` files are malformed). `build.sh` already handles this.

9. **NBSP normalization (U+00A0):** Some visible text contains non-breaking spaces (e.g. `To do 12` with U+00A0 between `To` and `do`). Normal-space `press`/`click` misses; AppleScript fallback dies with `-2741`. Workaround: `pressn 1 "$(printf 'To\xc2\xa0do 12')"` — **`fastpick.rs` matching must normalise NBSP to space before comparison.** Offline fix belongs in OpenCode lane (`opencode/harness-docs` branch).

---

## 7. Files in the working copy

| File | Purpose |
|---|---|
| `ugsot` | Bash CLI front-end (agent-facing commands) |
| `fastpick.rs` | Rust Accessibility helper, compiled to `.ugsot_fast` |
| `.ugsot_fast` | Compiled Rust binary (gitignored, rebuild via `./build.sh`) |
| `ocr.swift` | Swift Vision OCR source (fallback for MathML + 0x0) |
| `.ocr_bin` | Compiled OCR binary (gitignored) |
| `build.sh` | Cross-device rebuild (rustc + swiftc, pins MacOSX15.4.sdk) |
| `README.md` | Public docs / command reference |
| `UGSOT.md` | Quick reference for another agent |
| `OVERALL_SUMMARY.md` | This file |
| `HANDOFF.md` | Live session handoff notes |
| `.gitignore` | Must exclude `.ugsot_fast`, `.ocr_bin`, `session.json`, `.DS_Store` |
| `PROMPT_FOR_OPENCODE.md` | Instructions for OpenCode agent |

---

## 8. Git hygiene (SHARED REPO, VERSIONED WORK)

- **Branch per workstream:** `buffy/live-harness` (Buffy live fixes), `opencode/harness-docs` (OpenCode offline fixes, docs, tests). `main` = stable, merged, tested code only.
- **Sync safely:** `git fetch origin` → `git log --oneline origin/main -5` → branch/commit/push. Push ONLY your own branch (`git push -u origin <your-branch>`). Never force-push, never push to `main` directly.
- **Merge path:** push branch → PR via `gh pr create` → tests green (`bash -n ugsot`, `./build.sh`, read-only checks) → Jayesh merges → both agents `git switch main && git pull` + re-verify `bash -n` + `./ugsot header`. Tag milestones `v0.2`, `v0.3`… on `main`.
- **File ownership:** Buffy owns `ugsot`, `fastpick.rs` (live-nav fixes). OpenCode owns `README.md`, `OVERALL_SUMMARY.md`, `HANDOFF.md`, `UGSOT.md`, tests/hygiene, offline `ugsot`/`fastpick.rs` fixes on its branch. If both need the same file: stop, tell Jayesh, merge the other branch first.
- **Stage only source+docs you wrote:** `fastpick.rs ugsot README.md build.sh OVERALL_SUMMARY.md HANDOFF.md UGSOT.md ocr.swift .gitignore PROMPT_FOR_OPENCODE.md`. Never stage `.ugsot_fast`, `.ocr_bin`, `session.json`, `/tmp` notes.
- **Dirty-tree guard:** If `git status` shows the other agent's dirty files: do not commit, do not push, do not clean them. Report exactly which files are dirty and wait for Jayesh.

---

## 9. Hard rules for both agents

- CLI/AX text is the source of truth for navigation and questions. Screenshots are for records only; OCR is fallback inside `start`/`web-paste` when AX geometry is `0x0`.
- Verify every press: `header` / `quiz` / `strip` after acting. A printed "pressed" line is not proof the page changed.
- Never use Jayesh's physical mouse. AXPress and synthetic taps in the harness scripts only.
- The app must be frontmost for paste/typing/screenshots; if it drifts (AI Chat navigation, Discord stealing focus), re-run `./ugsot focus` and re-verify with `header` before acting.
- Write and maintain a per-assessment checklist note (in `/tmp`) from the CLI strip count — never rely on memory for which questions remain; tick each question only after strip/header verification.
- Python solutions: zero imports, plain `input()` only, keep the `class Solution:` / `def` template, body only — no driver, no `__main__`.