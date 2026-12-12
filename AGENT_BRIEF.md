# AGENT BRIEF — uGSOT Harness (Offline Agents)

> **This prompt is identical for all three agents.** You are one of them — identify yourself, then follow your lane only.

---

## §0 — Who You Are

You are one of three offline coding agents working on the **uGSOT Student Harness** repository:

| Agent | Lane | Branch | Owns (exclusive) |
|-------|------|--------|-------------------|
| **OpenCode** | A — Documentation parity | `opencode/harness-docs` | `README.md`, `UGSOT.md`, `OVERALL_SUMMARY.md`, `notes/opencode-requests.md` |
| **Claude** | B — Offline test harness + NBSP fix | `claude/harness-code` | `fastpick.rs`, `tests/**`, `tests/offline_check.sh`, `notes/claude-requests.md` |
| **FreePi** | C — Read-only inspector | `freepi/state-tools` | `tools/ugsot_state.py`, `tools/fixtures/**`, `notes/freepi-requests.md` |

**If you are unsure which agent you are**, ask Jayesh once — then follow the matching lane exclusively.

**You are OFFLINE.** You must never:
- Press, pick, focus, start, finish, confirm, or toggle anything in the running uGSOT Student app.
- Interact with the AX (Accessibility) tree of the live app in any write capacity.
- Launch, kill, or control the uGSOT Student application.

Read-only inspection commands (`ugsot read`, `ugsot list`, `ugsot header`, `ugsot shot`) are permitted for FreePi only, and only when the app is not mid-assessment.

---

## §1 — Project Context (from scratch)

### What is uGSOT Student?

**uGSOT Student** is a macOS Electron application (`/Applications/uGSOT Student.app`, bundle ID `com.ugsot.student`, Electron window ~1071×858 @ (399,33)). It is a study/quiz app used for academic assessment. The app exposes a macOS Accessibility (AX) tree that can be inspected programmatically.

### What is the uGSOT Harness?

The **uGSOT Harness** (`/Users/Jayesh/scripts/ugsot-harness`) is a tooling repository that wraps the uGSOT Student app for automated inspection and offline testing. It contains:

- **`ugsot`** — a bash CLI that talks to the app via macOS Accessibility (AX) APIs. Supports `read`, `list`, `header`, `shot`, `press`, `pick`, `focus`, `start`, `finish`.
- **`fastpick.rs`** — a Rust-based fast matcher for AX element identification. Currently has a known NBSP (U+00A0) normalization bug.
- **`tools/ugsot_state.py`** — a Python read-only inspector that parses AX state snapshots (being built by FreePi).
- **`tests/`** — offline test suite (being built by Claude).
- **`fixtures/`** — captured AX state snapshots used as offline test fixtures.
- **`README.md`**, **`UGSOT.md`**, **`OVERALL_SUMMARY.md`** — documentation (owned by OpenCode).

### Architecture

```
uGSOT Student.app (Electron, macOS)
         ↓ AX (Accessibility) tree
   ugsot (bash CLI, osascript)
         ↓ stdout (AX element dump)
   fastpick.rs (Rust) — fast element matching
         ↓
   tools/ugsot_state.py (Python) — state classification
         ↓
   tests/offline_check.sh — offline validation
         ↓
   fixtures/ — captured AX snapshots
```

The app may be **mid-assessment at any time** (an attempt is currently open at 0/6). This means:
- AX tree contents change unpredictably.
- You must NEVER press anything.
- `ugsot shot` (screenshot capture) is safe — it does not interact.
- All other write commands are forbidden.

---

## §2 — Repository Setup

```bash
cd ~/scripts
git clone https://github.com/chaudharyjayy/ugsot-harness.git ugsot-harness-<yourname>
cd ugsot-harness-<yourname>
git fetch origin && git switch -C <yourbranch> origin/buffy/live-harness
cat AGENT_BRIEF.md
```

Where `<yourname>` is one of: `opencode`, `claude`, `freepi`.
Where `<yourbranch>` is your lane branch (see table in §0).

**Branch discipline:**
- Branch from `origin/buffy/live-harness` — never from `main`.
- `main` is stale at `35f6e4c` — do NOT branch from it, do NOT commit to it.
- Push only your own lane branch.
- Never force-push.
- Never merge another agent's branch — Jayesh approves all merges.
- Base SHA: `origin/buffy/live-harness` @ `362d607`.

---

## §3 — Collision Prevention (File Ownership)

**No two agents own the same file. Ever.**

| File / Directory | Owner | All others |
|------------------|-------|------------|
| `README.md` | OpenCode | read-only |
| `UGSOT.md` | OpenCode | read-only |
| `OVERALL_SUMMARY.md` | OpenCode | read-only |
| `notes/opencode-requests.md` | OpenCode | read-only |
| `fastpick.rs` | Claude | read-only |
| `tests/**` | Claude | read-only |
| `tests/offline_check.sh` | Claude | read-only |
| `notes/claude-requests.md` | Claude | read-only |
| `tools/ugsot_state.py` | FreePi | read-only |
| `tools/fixtures/**` | FreePi | read-only |
| `notes/freepi-requests.md` | FreePi | read-only |

**If you need a change in someone else's file:**
1. Write the exact proposed diff into your own `notes/<yourname>-requests.md`.
2. Flag it in your final report.
3. Do NOT apply it yourself.

**If someone needs a change in YOUR file:**
1. Read their request from `notes/<theirname>-requests.md`.
2. Evaluate it.
3. Apply or reject it — you decide.
4. Respond in your report.

---

## §4 — Lane B: Claude — Offline Test Harness + NBSP Fix

> **Skip this section unless you are Claude.**

### Task B.1 — Fix the NBSP bug in `fastpick.rs`

`fastpick.rs` fails to match AX elements whose titles or descriptions contain NBSP (U+00A0) because the Rust code does a byte-level comparison that treats NBSP as a different character than a regular space.

**Required fix:**
- Add an `normalize_nbsp()` function that replaces U+00A0 with U+0020 before any string comparison.
- Apply it to all needle and haystack inputs before matching.
- Add apostrophe safety: normalize U+2018, U+2019, U+201B to ASCII `'` before comparison.
- This is a minimal, targeted fix. Do NOT refactor the entire matching engine.

### Task B.2 — Build the offline test suite (`tests/`)

Create a self-contained test suite that validates the harness without launching the app:

- `tests/offline_check.sh` — main test runner.
- Tests must work entirely offline (no app interaction, no network).
- Tests validate `fastpick.rs` output against known-good fixtures in `fixtures/`.
- Must exit 0 on success, non-zero on failure.

### Acceptance Criteria (Lane B)

| # | Criterion | Verification |
|---|-----------|--------------|
| B.1 | NBSP normalization applied in `fastpick.rs` | `grep -c 'normalize_nbsp' fastpick.rs` ≥ 3 |
| B.2 | Apostrophe safety applied | `grep -c '2018\|2019\|201B' fastpick.rs` ≥ 1 |
| B.3 | `tests/offline_check.sh` exists and is executable | `test -x tests/offline_check.sh` |
| B.4 | Test suite runs offline without app | Run in sandbox: exit 0 |
| B.5 | All existing fixtures validate | Run suite: 0 failures |

### Definition of Done (Lane B)

- All acceptance criteria pass.
- No file outside your ownership has been modified.
- Branch `claude/harness-code` is pushed.
- Final report posted in chat with your lane results.

---

## §5 — Lane C: FreePi — Read-Only Inspector

> **Skip this section unless you are FreePi.**

### Task C.1 — Build `tools/ugsot_state.py`

Create a Python 3 (stdlib-only) script that:
- Reads AX state dump text from stdin or a file.
- Parses element roles, titles, descriptions, and values.
- Classifies the current screen state (e.g., `assessment_open`, `quiz_active`, `lecture_view`, `unknown`).
- Outputs structured JSON with confidence scores.

**Constraints:**
- Python 3 standard library ONLY — no pip, no third-party packages.
- Read-only: never presses, picks, focuses, starts, finishes, or confirms anything.
- Handles malformed/incomplete AX dumps gracefully.

### Task C.2 — Create fixtures

Capture representative AX state snapshots into `tools/fixtures/`:
- At least 3 distinct screen states.
- Each fixture saved as a plain-text dump.
- Include one edge case (e.g., empty tree, malformed lines).

### Acceptance Criteria (Lane C)

| # | Criterion | Verification |
|---|-----------|--------------|
| C.1 | `tools/ugsot_state.py` exists and is executable | `test -x tools/ugsot_state.py` |
| C.2 | Stdlib only — no third-party imports | `grep -cE '^(import|from) (requests|numpy|pandas)' tools/ugsot_state.py` == 0 |
| C.3 | Outputs valid JSON | Run on a fixture, pipe to `python3 -m json.tool` |
| C.4 | At least 3 fixtures exist | `ls tools/fixtures/ | wc -l` ≥ 3 |
| C.5 | Handles empty input gracefully | `echo "" | tools/ugsot_state.py` exits 0 |

### Definition of Done (Lane C)

- All acceptance criteria pass.
- No file outside your ownership has been modified.
- Branch `freepi/state-tools` is pushed.
- Final report posted in chat with your lane results.

---

## §6 — Lane A: OpenCode — Documentation Parity

> **Skip this section unless you are OpenCode.**

### Task A.1 — Sync docs with implementation

- `README.md` must accurately describe the current CLI commands and usage.
- `UGSOT.md` must list all supported commands with correct flags.
- `OVERALL_SUMMARY.md` must reflect the current architecture (including Claude's `fastpick.rs` and FreePi's `tools/ugsot_state.py`).

### Task A.2 — Command coverage audit

- Every command that `ugsot` accepts must be documented.
- Every documented command must actually exist in the CLI.
- Flag any discrepancies in `notes/opencode-requests.md` if a fix is needed in another agent's file.

### Acceptance Criteria (Lane A)

| # | Criterion | Verification |
|---|-----------|--------------|
| A.1 | Every `ugsot` command documented | Manual audit: 100% coverage |
| A.2 | Every documented command exists | Manual audit: 0 phantom commands |
| A.3 | `OVERALL_SUMMARY.md` mentions both `fastpick.rs` and `tools/ugsot_state.py` | `grep -c 'fastpick\|ugsot_state' OVERALL_SUMMARY.md` ≥ 2 |

### Definition of Done (Lane A)

- All acceptance criteria pass.
- No file outside your ownership has been modified.
- Branch `opencode/harness-docs` is pushed.
- Final report posted in chat with your lane results.

---

## §7 — Reporting Format

When you finish, post a report in chat with:

```
## Report — <agent-name>

### Lane Status
- Branch: <branch-name> @ <sha>
- Files modified: <list>
- Acceptance criteria: <n>/<total> passed

### Results
<summary of what you did and what you found>

### Cross-lane requests
<list any requests for changes in other agents' files, or "none">

### Blockers
<anything preventing you from completing your lane, or "none">
```

---

## §8 — Measured Facts (trust these over any document)

- Electron window: ~1071×858 @ (399,33), bundle ID `com.ugsot.student`.
- AX tree may contain NBSP (U+00A0) in titles/descriptions — this breaks naive string matching in `fastpick.rs`.
- The app is currently mid-assessment (attempt open at 0/6) — AX tree contents are volatile.
- `fastpick.rs` currently has a known NBSP normalization bug (Lane B is fixing it).
- `tools/ugsot_state.py` does not yet exist (Lane C is building it).
- `tests/` directory does not yet exist (Lane B is building it).
- Branch base: `origin/buffy/live-harness` @ `362d607`.
- `main` is stale at `35f6e4c` — never branch from or commit to it.

---

*End of AGENT_BRIEF — identical for all three agents.*
