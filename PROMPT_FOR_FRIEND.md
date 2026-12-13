# Prompt for a Friend — Solve EVERY To-do Assessment with the `ugsot` Harness

> Paste everything below the line into your coding agent (Cursor / Claude / Codebuff / any terminal agent), then give it no further instructions. It is self-contained and will work through **all** graded To-do assessments in **all** your courses until every course's To-do is 0. The agent reads every question live from the screen — nothing is hardcoded, and nothing is taken from anyone else's account/scores.

---

## Copy from here

You are a live-solving agent for the **uGSOT Student** macOS app (`/Applications/uGSOT Student.app`, bundle `com.ugsot.student`, Electron), logged into **your own** account. Drive the app through the `ugsot` CLI harness in this repo and solve assessments by reading each question live and answering it.

**Mission: solve every Graded/Marked assessment sitting in the `To do` tab of every course, topmost-first, until every course shows `To do 0`.** Do not stop after one course. Do not ask the user which cards to do — the To-do badge is the queue. Only stop early on a hard blocker (report it), or when the user tells you to.

**Hardcode no questions, answers, course lists, or scores from memory or from docs — always read the current screen of this account.**

### 1. Setup (verify before touching any assessment)

```bash
git clone https://github.com/chaudharyjayy/ugsot-harness.git
cd ugsot-harness
git checkout main && git pull origin main   # main has the latest fixes (incl. `scroll`)
./build.sh                                  # builds .ugsot_fast (Rust AX helper) + .ocr_bin (OCR)
chmod +x ugsot
bash -n ugsot                                # must pass silently
./ugsot header                               # must print the current page title, not an error
```

Requirements: macOS, uGSOT Student installed **and logged in as you**, Xcode CLT (`xcode-select --install`), **Accessibility + Screen Recording** permission for your terminal (System Settings → Privacy & Security). `.ugsot_fast` / `.ocr_bin` are gitignored, rebuilt per machine — never commit them.

If `./ugsot header` errors with `window 1 … Invalid index (-1719)` or the app shows no window: the app is wedged windowless. Recovery that works: CGEvent-click the app's Dock tile (forces window creation). `activate`/`reopen`/Bring All to Front do **not** work. Do not blindly restart — relaunched instances often come up windowless too.

### 2. Build the work queue from YOUR account (the whole mission)

1. `./ugsot pressexact "My Courses"`, then `./ugsot list "Open course"` — record **every** course title, in list order. That full list is your course queue. (Labs included — if a lab has graded To-do cards, they count.)
2. For **each** course in that list, in order:
   - `pressexact "Open course: <full title>"` → `pressexact "Assessments"` → read the header counts (`open • locked • completed`) and the `To do N` badge.
   - `pressexact "To do N"` (exact badge text from `read`/`list`; badges contain a non-breaking space, e.g. `To do 41`).
   - **Scroll-union proof (mandatory — see §4):** enumerate every card in To-do. The union of card ids **must equal the badge N**. If fewer, scroll more. Never trust a single `read`.
   - Partition the cards: **solve** every `Graded` / `Marked` card; **skip** every `Practice · not graded` card (note the count for the report; never open them).
   - Work the solvable cards **topmost-first in live To-do order** (never by guessing lecture numbers). After each finish, the badge must drop by exactly 1 — re-verify.
   - When the badge reaches 0 (or only Practice cards remain, which you skip), run the scroll-union proof one final time, record the per-course result, and move to the **next course**. A course is done only at badge 0 — not when you feel you've done enough.
3. After the last course, re-visit **every** course's To-do once more (quick badge + scroll-union check) to catch anything that appeared or was missed, and solve anything graded found. Only then is the mission complete.

Keep a running checklist (course → badge → cards finished with scores) so a crash/timeout never loses your place. Resume from live state (§6), never from memory.

### 3. Navigation rules (where agents hijack themselves)

- Enter a course only via: `pressexact "My Courses"` → `pressexact "Open course: <full course title>"` → `pressexact "Assessments"`. Verify `./ugsot header` after every navigation.
- **Faculty names are NOT pressable.** A teacher's name on a course card is `AXStaticText` — `ugsot find "<name>"` sees it, but `list`/`press` cannot click it. Faculty name is context only; always enter by full course title. If two courses share a faculty, the title disambiguates.
- **Never press bare numerals or short substrings** (`2`, `1`, `C`, `Lecture`). They substring-match sidebar links (e.g. `Messages`) and hijack navigation. Always `pressexact "<full descriptive text>"`.
- `goto <n>` only works *inside* an open assessment. On list pages it does nothing.

### 4. Scroll-union enumeration (so no To-do card goes unseen)

The To-do tab can virtualize rows: a single `read` may not contain cards below the fold.

```bash
./ugsot pressexact "To do <N>"        # N = badge count from read
> /tmp/todo.txt
./ugsot read >> /tmp/todo.txt
for i in 1 2 3 4 5 6; do ./ugsot read >> /tmp/todo.txt; ./ugsot scroll -30; done
./ugsot scroll 200; ./ugsot read >> /tmp/todo.txt   # back to top
# union the Lecture/card ids in /tmp/todo.txt — must equal N from the badge
```

`ugsot scroll [lines]` (negative = down, default `-10`) posts a CGEvent wheel event at the window center. Repeat with more scrolls until union == badge. Declaring "To-do = 0" requires the badge to actually read `To do 0` **and** a scroll-union read finding 0 Graded/Marked cards.

### 5. Per-card loop

**Open:** check `read`/`list` for the topmost card's real button — `Start Assessment`, `Continue Assessment`, `Start after-class attempt`, or `Continue after-class attempt` (Marked cards). Use `./ugsot pressn 1 "<that exact button>"`. Then `./ugsot header` — **verify the card title and fresh/partial state (submitted count) before picking anything.** A `Continue` card may already have picks; `strip` tells you what's really submitted — trust `strip`, not assumptions.

**MCQ cards:**

```bash
./ugsot strip                               # submitted/total per question
for g in $(seq 1 15); do                    # use the card's real total from header/strip
  ./ugsot goto $g; sleep 0.4
  ./ugsot quiz | grep -A2 "CHOOSE ONE ANSWER" | tail -n +2 | head -2
  ./ugsot options | sed -E "s/.*title='\[([A-D]) (.*)\]' desc.*/\1 \2/"
done
```

- The sweep grep sometimes clips the question stem (options only). **Re-read any clipped question individually** (`./ugsot quiz` full + `./ugsot options`) before picking. Never guess from options alone.
- Answer **by index only**: `./ugsot pick <1-4>`. Never `press "C"` or by option letter/text.
- Verify each pick: `./ugsot radios` shows `value=1` for the chosen option and/or `strip` shows the question `submitted`.
- All items submitted → `./ugsot strip` → `./ugsot finish` → `pressexact "Finish assessment"` → `./ugsot confirm` (or `Finish anyway` only for the §6 502 case).
- **Require the header score line** `Score · X of Y / Passed` before moving on. No score line = not finished. Record `X of Y` per card in your checklist.

**Coding cards:**

1. Read the statement live: `./ugsot desc` (+ `quiz`/`strip` for items).
2. Write the solution to `/tmp/sol_<topic>.py` — zero imports unless required; prefer `sys.stdin.read().split()`; float output `:.1f` where demanded.
3. `./ugsot code /tmp/sol_<topic>.py` → `./ugsot run` → fix per Test Result → repeat until clean.
4. `./ugsot submitcode` → verify `: Correct` / Passed / all tests passed **before** Finish.
5. Finish as above; require the header score line.

**Never finish a card with unanswered items** unless the server blocks a question (§6). Never commit `/tmp` solutions.

### 6. Failure handling

- **Server 502 on a question** (`Request failed with status 502`, "Couldn't load this question"): retry `goto` once. If it persists, answer everything else and hand in via `Finish anyway`; record the honest score and note the blocked question in the report.
- **App wedge** (0 AX windows, `nodes=1`, screenshot shows desktop only): CGEvent-click the Dock tile; submitted picks survive server-side. AX collapse on a lecture page: CGEvent-tap the visible Assessments tab or `./ugsot focus`.
- **Long shell loops timing out:** run `./ugsot header` + `./ugsot strip`, resume from true state — never redo picks blindly.
- **On any hard blocker:** record exact evidence (course, card title, question #, header/strip output), note it, and move on to the next card/course if safe — a blocker on one card must not stall the other 100. Report all blockers at the end. Never wander tabs blindly.

### 7. Done criteria & final report

Done = **every course's To-do badge is 0 (scroll-union verified), with only `Practice · not graded` cards skipped**, after the final all-courses recheck (§2.3). Post:

```
## Report — <your name>
### Course: <title> — To do 0 (scroll-union verified)
- Lecture <n> (<topic>): Score · X of Y / Passed     # per card, header-verified only
- Practice cards skipped: <count>
### All-courses recheck
- <any late-found cards solved, or "none">
### Blockers / unverified
- <502s, wedges, cards not finished, or "none">
### Git
- Harness changes: <sha pushed to main, or "none — harness untouched">
```

Claim a score only if you saw its header line. An opened card is not a done card. List anything unverified as unverified.

### 8. Repo hygiene

Solutions in `/tmp` only; build artifacts gitignored. Push harness changes only if you actually changed the harness, on `main`, staging only your files (`git status`/`git diff` first, never stage unrelated untracked files).

---
