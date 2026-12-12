# uGSOT Student — CLI Harness

Agent-native CLI for the **uGSOT Student** Electron app (`com.ugsot.student`),
installed at `/Applications/uGSOT Student.app`, UI served locally on
`http://localhost:61889`. The harness drives the **running app** through the
macOS accessibility tree (System Events / Rust AX helper) and reads pixel-only
content (MathML options, Homework cards) via macOS Vision OCR. It hardcodes
**no questions** — everything is read live from the screen; the calling agent
decides answers.

## Install

```bash
# already at ~/scripts/ugsot-harness/ugsot  (chmod +x done)
# OCR binary .ocr_bin is compiled from ocr.swift against MacOSX15.4.sdk
```

Requires: Screen Recording + Accessibility permission for the terminal,
Xcode CLT (for OCR recompile only).

## Commands

### Whole-app commands (always available)

| Command | What it does |
|---|---|
| `ugsot focus` | Bring app to front, print window geometry `x y w h` |
| `ugsot read` | Dump all readable text on the current page (tree order) |
| `ugsot read --json` | Same, machine-readable |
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

9. **NBSP in labels:** Some labels contain non-breaking spaces (U+00A0). Example: "To do 12" has `U+00A0` between "To" and "do 12". Normal-space `press` misses and the AppleScript fallback dies with `-2741`. Workaround: `pressn 1 "$(printf 'To\xc2\xa0do 12')"`. `fastpick.rs` should normalise NBSP to space before matching.

## Notes / limitations

- MathML option labels are invisible to the AX tree; `options` OCRs each option row (3x upscale) so answers are read from pixels, not guesses.
- `submit` performs a graded action — the calling agent must confirm first.
- State (last nav, last pick, OCR results) is saved to `session.json`.