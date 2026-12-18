#!/bin/bash
# Run production selectors and exercise command dispatch without touching the GUI.
set -euo pipefail
cd "$(dirname "$0")/.."
test_dir=$(mktemp -d)
trap 'rm -r "$test_dir"' EXIT
sdk=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk
if [[ -d "$sdk" ]]; then export SDKROOT="$sdk"; fi
sh -n ugsot
bash -n tools/legacy.sh
bash -n build.sh
rustc --edition 2021 --test tests/offline_tests.rs -o "$test_dir/tests"
"$test_dir/tests"
rustc --edition 2021 fastpick.rs -o "$test_dir/ugsot-cli"
cp ugsot "$test_dir/ugsot"
unset UGSOT_NO_FAST
cli="$test_dir/ugsot"
"$cli" --help | grep 'open-todo'
[[ "$("$cli" state)" == '{}' ]]
for flag in --dry --dry-run -n dry-run; do
  [[ "$("$cli" webpaste missing.html "$flag")" == 'DRY '* ]]
done
expect_usage_error() {
  local status=0
  "$cli" "$@" > /dev/null 2>&1 || status=$?
  [[ "$status" -eq 2 ]] || { echo "Unexpected status $status for $*" >&2; exit 1; }
}
expect_usage_error pick 0
expect_usage_error pressn 0 label
expect_usage_error exam pick 1
expect_usage_error brief --unknown
expect_usage_error question --unknown
expect_usage_error question --json --json
expect_usage_error exam question
expect_usage_error open-todo ''
expect_usage_error web only-one-file
expect_usage_error scroll invalid
expect_usage_error unknown
echo "Offline CLI checks passed"
