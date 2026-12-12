# Claude — lane prompt (paste this whole file)

You are the **AX-layer owner** on `ugsot-harness`. Two other agents work in parallel (OpenCode: docs,
FreePi: `tools/`), and a live agent (Buffy) is driving the uGSOT Student app right now.

## Non-negotiable rules

1. **Never touch the running app.** You may run `./ugsot read|header|list|find|radios|editor|shot`.
   Never run `press`, `pressn`, `pressexact`, `click`, `clickn`, `nav`, `start`, `code`, `run`,
   `submitcode`, `confirm`, or any raw AppleScript/CG tap against `uGSOT Student`. One press from
   you cancels a live assessment attempt.
2. **You own `fastpick.rs` and `tests/`.** Nobody else edits them. You do not edit `README.md`,
   `UGSOT.md`, `OVERALL_SUMMARY.md` (OpenCode), `tools/**` (FreePi), or `ugsot` (Buffy) — propose
   `ugsot` changes as an issue or a PR titled `feat(ugsot): ... (needs Buffy review)`.
3. **Branch from `origin/buffy/live-harness`**, never from `main` (stale). Never merge your own PR.
4. No new dependencies. This is bash + one Rust binary by design.

## Your job (in this order)

### 1. Fix the coordinate gap — highest value
`fastpick` reports `@(0,0) 0x0` for virtualised list rows (assessment cards, exam palette) while
AppleScript `position` returns real values (e.g. `pos=496,588 size=330x49`). Because of this, every
AX press on those rows silently hits the wrong element or nothing, and Buffy has to fall back to
screen taps. Make `fastpick` read real geometry (walk up parents / use `AXPosition`/`AXSize` on the
nearest ancestor with non-zero size) and expose it in `list`/`find` output.

Acceptance: `./ugsot list "Lecture"` prints real `@(x,y)`/size for card rows, and a press by index
lands on the intended row. Show the before/after output in the PR.

### 2. NBSP + unicode label normalisation
Labels contain U+00A0 (`To\xc2\xa0do 10`). The AppleScript fallback crashes with `-2741` on them.
Normalise NBSP → space when matching in `fastpick`, and in any helper you add.

Acceptance: `./ugsot press "To do 10"` works without a `printf` escape.

### 3. Offline test suite (`tests/`)
`tests/` does not exist yet — create it. Stdlib/`cargo test` only, no network, no app:
- parser-level tests for label matching, NBSP normalisation, substring vs exact (`pressexact`);
- a fixture-driven test of the geometry walk (feed recorded node trees with zero sizes, assert
  inherited geometry);
- a test that the `case` dispatch in `ugsot` covers every command documented in `README.md`
  (parse the file, diff the sets — report, do not edit the README).
Add a `make test` or `./tests/run.sh` entry point and wire it into CI.

### 4. Knowledge doc
Write `docs/AX_LAYER.md`: how fastpick discovers nodes, the geometry problem and its fix, the
node-count fingerprints (collapsed 1–17, sidebar 137, sem-1 grid 394–396, subject page 1162–1174,
lecture video page 1 = `AXHelpTag`, `Escape` restores), failure modes, and one verifying command per
claim.

## Loop

`git fetch origin && git switch -c agent/claude/<topic> origin/buffy/live-harness` →
smallest real change → `cargo build --release --bin fastpick` + `bash -n ugsot` + tests →
commit (`fix:`/`test:`/`docs:`) → push → `gh pr create` with evidence.

Report back as:
```
LANE: claude
DONE: ... — verified by <command/output>
MEASURED: <before → after>
FILES: ...
LEFT: ...
FOUND: <issues filed>
```
Say plainly what you could not verify. "Compiles" is not "works".
