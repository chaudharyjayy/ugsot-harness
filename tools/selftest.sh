#!/usr/bin/env bash
# Lane C selftest — runs tools/state.py over tools/fixtures/ and compares
# against expected.tsv. App not needed; python3 stdlib only.
set -u
cd "$(dirname "$0")/.."
EXPECTED="${1:-tools/fixtures/expected.tsv}"
fail=0
n=0
while IFS=$'\t' read -r name want; do
  case "$name" in ''|'#'*) continue ;; esac
  f="tools/fixtures/$name.txt"
  if [ ! -f "$f" ]; then
    echo "FAIL $name (fixture missing)"
    fail=1
    continue
  fi
  if ! out=$(python3 tools/state.py --text "$f" 2>/tmp/state_err.$$); then
    echo "FAIL $name (state.py exited non-zero)"; cat /tmp/state_err.$$; fail=1; continue
  fi
  got=$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["state"])')
  nev=$(printf '%s' "$out" | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["evidence"]))')
  n=$((n + 1))
  if [ "$got" != "$want" ]; then
    echo "FAIL $name expected=$want got=$got"
    fail=1
  elif [ "$got" != "unknown" ] && [ "$nev" -eq 0 ]; then
    echo "FAIL $name (classification cites no evidence)"
    fail=1
  else
    echo "ok   $name -> $got"
  fi
done < "$EXPECTED"
rm -f /tmp/state_err.$$
echo "$n fixture(s) checked"
[ $fail -eq 0 ] && echo "selftest: all green" || echo "selftest: FAILURES"
exit $fail
