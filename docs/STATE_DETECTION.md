# State detection — how `tools/state.py` decides (Lane C, FreePi)

One classifier, 11 classes, every decision cited. Run:

```bash
python3 tools/state.py --text tools/fixtures/<name>.txt
```

## Class table

| # | Class | Exact literals (normalized) | Node fingerprint | Fixture | Provenance |
|---|---|---|---|---|---|
| 1 | `results` | `Score:` + `/ 100` | — | `results.txt` | real (ASSESSMENT_LOGIC_CORES §4 capture) |
| 2 | `lecture_video` | `AXHelpTag` | `nodes == 1` | `lecture_video.txt` | synthetic |
| 3 | `attempt_lab` | `LINUX LAB` / `Machine ready` | — | `attempt_lab.txt` | synthetic |
| 4 | `attempt_web` | `Live preview` (+`index.html`, `styles.css`) | — | `attempt_web.txt` | **real** (12 Dec live capture) |
| 5 | `attempt_mcq` | `QUESTION <n> OF <m>`, `CHOOSE ONE ANSWER` | — | `attempt_mcq.txt` | synthetic |
| 6 | `assessment_list` | `Assessments` + `To do` + `All <n>` | — | `assessment_list.txt` | synthetic (NBSP preserved in fixture) |
| 7 | `course_grid` | `My Courses` | nodes 390–400 | `course_grid.txt` | synthetic |
| 8 | `subject_page` | — | nodes 1150–1180 | `subject_page.txt` | synthetic |
| 9 | `sidebar_only` | — | nodes 130–145 | `sidebar_only.txt` | synthetic (labels from real sidebar) |
| 10 | `collapsed` | — | nodes 2–17 | `collapsed.txt` | synthetic |
| 11 | `unknown` | — (evidence empty by design) | none matched | `unknown.txt` | synthetic, deliberately ambiguous |

Node-count fingerprints measured by Buffy (AGENT_BRIEF §5): collapsed 1–17,
sidebar 137, grid 394–396, subject 1162–1174, lecture video 1 = AXHelpTag.

## Rules that matter

- **Order is part of the contract**: first match wins, top to bottom as
  tabled. `assessment_list` is checked before `course_grid`/`subject_page`
  because a subject page's Assessments tab carries the same literals.
- `"My Courses"` appears in the sidebar of every page — it alone never
  decides `course_grid`; the 394–396 fingerprint must agree.
- NBSP (`U+00A0`) in `To do 12` is normalized to a plain space before
  matching; cited evidence is the normalized literal (`To do`).
- `unknown` returns `confidence: low` and **empty evidence** — that is the
  honest "I could not tell you", not a bug. `selftest.sh` requires evidence
  for every non-unknown classification.

## Adding a fixture when a new screen appears

1. Capture read-only: `./ugsot header > tools/fixtures/<new>.txt-head;
   ./ugsot read >> tools/fixtures/<new>.txt` (or one combined capture file).
2. Add a row to `tools/fixtures/expected.tsv`: `<name>\t<class>`.
3. Add the class to `KNOWN` decision order in `tools/state.py` with its
   decisive literal(s) and/or fingerprint, **above** anything it could
   shadow.
4. `bash tools/selftest.sh` must stay green; document the literal here.

## One verifying command per claim

```bash
python3 tools/state.py --text tools/fixtures/results.txt          # -> results
python3 tools/state.py --text tools/fixtures/attempt_web.txt      # -> attempt_web
python3 tools/state.py --text tools/fixtures/attempt_mcq.txt      # -> attempt_mcq
python3 tools/state.py --text tools/fixtures/assessment_list.txt  # -> assessment_list
python3 tools/state.py --text tools/fixtures/lecture_video.txt    # -> lecture_video
python3 tools/state.py --text tools/fixtures/course_grid.txt      # -> course_grid
python3 tools/state.py --text tools/fixtures/subject_page.txt     # -> subject_page
python3 tools/state.py --text tools/fixtures/sidebar_only.txt     # -> sidebar_only
python3 tools/state.py --text tools/fixtures/collapsed.txt        # -> collapsed
python3 tools/state.py --text tools/fixtures/attempt_lab.txt      # -> attempt_lab
python3 tools/state.py --text tools/fixtures/unknown.txt          # -> unknown
bash tools/selftest.sh                                            # all green, app closed
```

## Honest limits

- Only `attempt_web` and `results` rest on real captures; every other
  fixture is synthetic (built from measured literals/counts, no PII). Replace
  each with a real capture as soon as the app can be navigated to that
  screen — the expected.tsv row does not change.
- The `STRIP … nodes=N` line is assumed stable across attempt flavours.
