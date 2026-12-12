#!/usr/bin/env bash
# Lane C offline selftest — runs fully with the app closed.
# Good fixtures must classify + verify clean; broken fixtures must be rejected.
set -u
cd "$(dirname "$0")/.."
DIR="${1:-tools/fixtures}"
GOOD="live-attempt-web doc-rubric-results synthetic-mcq synthetic-rubric-complete"
BROKEN="broken-attempt synthetic-rubric-broken"
fail=0
for stem in $GOOD; do
  out=$(python3 tools/state.py --fixture "$stem" --fixtures-dir "$DIR" --verify 2>/tmp/state_err.$$)
  rc=$?
  if [ $rc -ne 0 ]; then
    echo "FAIL $stem (exit $rc)"; cat /tmp/state_err.$$; fail=1
  elif ! echo "$out" | python3 -m json.tool >/dev/null 2>&1; then
    echo "FAIL $stem (output is not valid JSON)"; fail=1
  else
    echo "PASS $stem"
  fi
done
for stem in $BROKEN; do
  if python3 tools/state.py --fixture "$stem" --fixtures-dir "$DIR" --verify >/dev/null 2>&1; then
    echo "FAIL $stem (--verify should have rejected it)"; fail=1
  else
    echo "PASS $stem (verify correctly rejected)"
  fi
done
rm -f /tmp/state_err.$$
[ $fail -eq 0 ] && echo "selftest: all green" || echo "selftest: FAILURES"
exit $fail
