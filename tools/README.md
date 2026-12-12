# tools/ — screen-state extractor (Lane C, FreePi)

`state.py` turns what the uGSOT app is showing into one JSON model, so a driver
never has to re-parse prose per screen. **Read-only by construction**: it shells
out only to `ugsot read`, `header`, `list`, `radios` — it cannot press, pick,
focus, start or finish. Python 3 standard library only, zero pip installs.

## Usage

```bash
python3 tools/state.py                        # live capture (app must be running)
python3 tools/state.py --fixture live-attempt-web --verify   # offline, from fixtures
bash tools/selftest.sh                        # all fixtures, app closed
```

Exit codes: `0` ok, `1` live capture failed, `2` `--verify` found a violation.

## Schema (one JSON object)

| Field | Meaning | Source |
|---|---|---|
| `screen` | `grid` \| `course-lectures` \| `course-assessments` \| `attempt` \| `rubric` \| `unknown` | classification, see below |
| `source` | `live` or `fixture:<name>` | provenance |
| `attempt.kind` | `in-class-after-class` \| `in-class-practice` \| `post-class` \| null | read: "marked on its own" / "not graded" / "Post-class" |
| `attempt.items_total` / `items_done` | attempt counter | header `STRIP submitted=N total=M` |
| `attempt.question` | `{n, of, kind}` from `QUESTION n OF m` (MCQ numbering restarts per kind) | read |
| `attempt.item_kinds_observed` | kinds actually observed (never guessed for unseen items) | read+list+radios |
| `attempt.countdown` | `HH:MM:SS` deadline line | read |
| `attempt.nav_locked` | "Exam in progress..." banner seen | read |
| `current_item` | `{kind, title, points, files}` for the item on screen | read + list |
| `items` | item buttons: `{stem, status}` (`: Not attempted/Attempted/Submitted`) | list descs |
| `options` | MCQ options `{letter, text}` | `radios` (`RADIO @(...) title='A' value='...'`) |
| `rubric` | results checklist `[{check, score, max, context}]` | read |
| `rubric_total` | `{score, max}` from `Score: X / 100` | read |
| `policies` | policy lines (autosave, best-submit, tab-switch recording, deadline) | header+read |
| `evidence` | `read_lines`, `radios_lines`, `list_nodes`, `header_lines` | raw counts |
| `warnings` | honest caveats (e.g. abbreviated rubric capture) | parser |

Matching normalises NBSP (`U+00A0`) / zero-width chars **for matching only**;
kept text is verbatim.

## Detection rules

1. **rubric** — `Score: X / 100` present, or ≥3 `n / m` check lines.
2. **attempt** — header first line `ASSESSMENT` or a `STRIP` line.
3. **course-assessments** — pressable descs contain `Start after-class attempt`
   or a `To do` filter label (NBSP-normalised match).
4. **course-lectures** — `Start Assessment` descs plus `Lecture` in read.
5. **grid** — `My Courses` + `Semester` in read (conservative; see Unverified).
6. Otherwise **unknown** — a valid, honest answer.

Current-item kind: `web` if `Live preview`/file-tab buttons present, else
`code` if `class Solution` in read, else `mcq` if options or `STRIP radios>0`.

## What is deliberately not modelled

- Kinds of items not currently on screen (only the shown item is classified).
- anything not present in the four captured outputs — no guessing, no defaults.

## Fixture provenance

| Fixture | Provenance |
|---|---|
| `live-attempt-web.*` | **Real** read-only capture, 12 Dec, Lecture 22 after-class attempt (web item, 0/7). |
| `doc-rubric-results.read` | **Real** Results capture quoted in `ASSESSMENT_LOGIC_CORES.md` §4 (abbreviated there with `...`). |
| `synthetic-mcq.*`, `synthetic-rubric-complete/broken` | **Synthetic**, clearly named; exercise parser paths no live capture covers yet. |
| `broken-attempt.*` | Real capture with `STRIP submitted` corrupted 0→9; `--verify` must reject. |

## Unverified (honest limits)

- **grid / course-lectures / course-assessments screens**: unreachable live
  while an attempt is open (nav tabs lock — measured fact), so no real
  fixtures yet and rules 3–5 rest on doc descriptions only. Classify as
  `unknown` rather than trust them until real captures land.
- **MCQ radios via fast path**: format taken from `fastpick.rs` header docs;
  no real MCQ capture yet (current attempt is on a web item).
- **rubric label vs reason split**: `check` is the nearest preceding text
  line; a full 10-check capture is needed to pin the exact pairing.
- Header `STRIP` line is assumed stable across attempt flavours.
