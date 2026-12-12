# tools/ — screen-state classifier (Lane C, FreePi)

`state.py` answers one question: **which screen is the uGSOT app on?** It
classifies a captured `./ugsot read` (+ header) output into one of 11 classes
and cites the literal substring(s) that decided it. Standard library only,
zero pip installs. **Read-only by construction** — it shells out only to
`ugsot read` / `header`; it cannot press, pick, focus, start or finish.

## Usage

```bash
python3 tools/state.py --text tools/fixtures/attempt_web.txt   # classify a capture
python3 tools/state.py --json capture.json                     # {"read": ..., "header": ...}
python3 tools/state.py --live                                  # read-only live capture
bash tools/selftest.sh                                         # all fixtures vs expected.tsv, app closed
```

Output: one JSON object — `{"state", "evidence", "confidence", "nodes", "source"}`.

- `state` — one of the 11 classes (below).
- `evidence` — the literal substring(s) that decided it (normalized form:
  NBSP U+00A0 is matched as a plain space, so `"To do 12"` is cited as
  `"To do"`). Empty **only** for `unknown`, by design.
- `confidence` — `high` (decisive literal / structural), `medium`
  (node-count fingerprint only), `low` (unknown).
- `nodes` — node count from the `STRIP … nodes=N` header line, when present.

## Classes and decision order

Checked top to bottom; first match wins:

1. `results` — `Score:` **and** `/ 100` (the Results rubric).
2. `lecture_video` — `nodes == 1` (STRIP) or `AXHelpTag` present.
3. `attempt_lab` — `LINUX LAB` or `Machine ready`.
4. `attempt_web` — `Live preview` (+ `index.html` / `styles.css` as extra evidence when present).
5. `attempt_mcq` — `QUESTION n OF m` or `CHOOSE ONE ANSWER`.
6. `assessment_list` — `Assessments` + `To do` + `All <n>` (NBSP in "To do N" is normalized).
7. `course_grid` — `My Courses` **and** nodes 390–400 ("My Courses" is in the sidebar of every page, so the fingerprint decides).
8. `subject_page` — nodes 1150–1180.
9. `sidebar_only` — nodes 130–145.
10. `collapsed` — nodes 2–17.
11. `unknown` — nothing matched; honest fallback.

## What is deliberately not modelled

- Item kinds, options, rubric entries, item stems — the richer JSON model
  lives in this file's history (`13667f9`); this rewrite is the
  classifier-only interface the lane spec asks for.
- Anything not present in the captured text — no guessing, no defaults.

## Fixture provenance (see docs/STATE_DETECTION.md for the full table)

| Fixture | Provenance |
|---|---|
| `attempt_web.txt` | **Real** capture (12 Dec, header + read, attempt page). |
| `results.txt` | **Real** Results capture quoted in `ASSESSMENT_LOGIC_CORES.md` §4. |
| all others | **Synthetic**, built from measured literals/node counts; no PII in any fixture. |

## Unverified (honest limits)

- `course_grid` / `subject_page` / `sidebar_only` / `collapsed` /
  `lecture_video` / `assessment_list` / `attempt_lab` / `attempt_mcq`
  fixtures are synthetic — the app sat on one screen (attempt) while this
  lane ran, and offline agents must not navigate. Rules are grounded in
  measured literals and node-count fingerprints, but a real capture per
  class should replace each synthetic fixture as soon as navigation is
  possible.
