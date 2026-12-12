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

### Whole-app commands (always available)

| Command | What it does |
|---|---|
| `ugsot focus` | Bring app to front, print window geometry |
| `ugsot read` | Dump all readable text on the current page (tree order) |
| `ugsot read --json` | Same output as `read`, machine-readable JSON |
| `ugsot run` | Run a quick sanity check (prints `RUN_OK` if harness works) |
| `ugsot nav <tab>` | Click a sidebar/nav item by visible text (e.g. `ugsot nav Homework`) |
| `ugsot click <text>` | Click any element whose visible text matches (first match) |
| `ugsot clickn <n> <text>` | Click the n-th match for `<text>` (1-indexed) |
| `ugsot press <text>` | AXPress by visible text (Accessibility press, works on 0x0 geometry) |
| `ugsot pressn <n> <text>` | AXPress the n-th match for `<text>` |
| `ugsot pressexact <text>` | AXPress exact AXTitle match (no substring) |
| `ugsot list [s]` | List all AX nodes with geometry; optionally filter by substring `s` |
| `ugsot find <text>` | Find AX nodes by text (exact + substring), show index/geometry |
| `ugsot header` | Print assessment header: `ASSESSMENT • <total>` + `<done>/<total>` |
| `ugsot shot [path]` | Screenshot the app window (default: `/tmp/ugsot_shot.png`) |

### Assessment commands (Homework page / inside assessment)

| Command | What it does |
|---|---|
| `ugsot quiz` | Quiz status: page heading, progress (n/m), question text, option letters |
| `ugsot desc` | Full problem Description (WebDev) via AX |
| `ugsot results` | Results pane checks (WebDev) |
| `ugsot options` | OCR every radio option row (A–D) |
| `ugsot radios` | List radio options: index, label, selected, geometry |
| `ugsot pick <1-4>` | Select a radio option (1=A, 2=B, 3=C, 4=D) |
| `ugsot strip` | Question-strip status (not attempted / submitted) |
| `ugsot goto <n>` | Jump to question n (strip index, 1-indexed) |
| `ugsot gotoname <title>` | Jump to section by exact title (e.g. `</> CODING`, `• QUIZ`) |
| `ugsot next` / `prev` | Next / Previous question |
| `ugsot start` | Start the top Homework card (Start → / Continue →) |
| `ugsot finish` | Press "Finish assessment" |
| `ugsot confirm` | Press the exact `Finish` button in the dialog |
| `ugsot back` | Press `Back` on the results screen |

### Coding / WebDev commands (inside assessment)

| Command | What it does |
|---|---|
| `ugsot code <file>` | Paste a solution into the coding editor (pbcopy + Cmd+A + Cmd+V) |
| `ugsot run` | AXPress `Run` button (visible sample tests only) |
| `ugsot submitcode` | AXPress `Submit` button (runs ALL tests: samples + hidden) |
| `ugsot editor` | Read editor contents (unreliable — verify by screenshot+OCR) |
| `ugsot web <html> <css>` | Paste WebDev files (separate HTML + CSS) |
| `ugsot webinline <file>` | Paste single WebDev file |

### Rust-only direct commands (same names, dry-run safe)

| Command | What it does |
|---|---|
| `./.ugsot_fast <cmd> [--dry]` | Direct Rust helper; `--dry` prints what would be pressed without pressing |

## Standard loop (command-verified, no screenshot-reading for navigation)

```bash
ugsot nav Homework
ugsot start                 # or click the card manually, then verify
ugsot quiz                  # read question + progress
ugsot options               # OCR options (MathML is AX-invisible)
# … agent solves …
ugsot pick 2                # select correct option
ugsot header                # verify answer saved + strip increment
ugsot strip                 # verify question strip updated
ugsot next                  # advance; re-read quiz + options every step
# … when all done …
ugsot finish                # dialog must say "Every question is answered."
ugsot confirm               # exact Finish button
ugsot back                  # return to Homework for the next assessment
```

**Critical:** After every `pick`/`next`/`prev`/`goto`, verify with `ugsot header` + `ugsot strip`. Never assume content — always re-run `quiz`/`options` after navigating. OCR is fallback **only** when AX geometry is `0x0` and a tap is unavoidable. No screenshot-reading for navigation decisions.

## Fast path (Rust)

AX reads/presses (`quiz desc options radios pick next prev goto gotoname strip finish confirm back`) go through `.ugsot_fast` (source: `fastpick.rs`) when present — one native process, ~0.04s vs ~0.25s+ per `osascript` spawn, with the original AppleScript kept as fallback. Force the AppleScript path with `UGSOT_NO_FAST=1`. A press is only trusted when the helper reports a real target; empty/`not found` output falls through to AppleScript. Dry-run flags (`--dry`) must never press anything.

## Known limits (verified 2026-12-12)

1. **AXEnhanced requirement:** Electron only builds its renderer Accessibility tree when the **app element** (not window) has `AXEnhancedUserInterface=true`. Without it the AX tree collapses to ~10 nodes and every CLI command returns empty. The fix is in: `fastpick.rs` sets it via `AXUIElementSetAttributeValue` on every run (with a ≤10-node retry), and bash `ensure_ax()` does the same for AppleScript paths. **Never remove either.**

2. **Visited-set walk:** After Enhanced is on, the app element lists itself as its own AXChild. `fastpick.rs` `walk()` uses a `HashSet<usize>` visited set — **do not remove it** or the walk loops to 11k+ nodes.

3. **`start` danger on skipped assessments:** When skipped assessments show `Continue →` cards, the AXPress-by-text path can reopen a skipped drag-drop assessment. That assessment stays **SKIPPED forever**. Never "improve" `start` to blindly AXPress the first Start/Continue.

4. **Duplicate labels:** Multiple elements share the same visible text (e.g. two "My Courses" links: sidebar + in-page "Go to My Courses"). First-match `press`/`click` can silently no-op. **Index with `./ugsot list <text>`, act with `pressn`/`clickn`, then verify with `./ugsot header`.**

5. **Zero geometry nodes:** Many AX nodes report `@(0,0) 0x0` — AXPress by text works, coordinate taps do not. **Do not add coordinate-tap fallbacks for those.**

6. **Linux Lab VMs:** No `sudo` (already root). Checker `verifyCommands` may fail on untracked VM helper files (e.g. `.lesshst`) — fix is `echo .lesshst >> .git/info/exclude` inside the VM, never committing the helper.

7. **Practice/submit POSTs:** NOT in the Electron cache; GET task payloads are cachable. Do not invent a cache-based submit path.

8. **Build SDK requirement:** `rustc` must use `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk` (the default SDK's `.tbd` files are malformed). `build.sh` already handles this.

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
