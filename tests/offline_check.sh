#!/bin/bash
# offline_check.sh - Self-test script for ugsot-harness offline testing
# Verifies geometry walk, NBSP normalization, and basic functionality
#
# Usage: ./tests/offline_check.sh
#
# Exit codes:
#   0 - All tests passed
#   1 - One or more tests failed
#   2 - Script error (missing dependencies, etc.)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

PASS=0
FAIL=0

log_pass() {
    echo -e "${GREEN}✓ PASS${NC}: $1"
    PASS=$((PASS + 1))
}

log_fail() {
    echo -e "${RED}✗ FAIL${NC}: $1"
    FAIL=$((FAIL + 1))
}

log_info() {
    echo -e "${YELLOW}INFO${NC}: $1"
}

# Check prerequisites
check_prereqs() {
    local missing=()

    if ! command -v rustc &> /dev/null; then
        missing+=("rustc")
    fi

    if ! command -v grep &> /dev/null; then
        missing+=("grep")
    fi

    if ! command -v sed &> /dev/null; then
        missing+=("sed")
    fi

    if ! command -v awk &> /dev/null; then
        missing+=("awk")
    fi

    if [ ${#missing[@]} -gt 0 ]; then
        echo "Missing required tools: ${missing[*]}"
        exit 2
    fi

    log_info "All prerequisites satisfied"
}

# Test 1: Verify fastpick.rs has geometry walk function
test_geometry_walk_function() {
    log_info "Testing geometry walk function existence..."

    if grep -q "fn ancestor_real_geometry" "$ROOT_DIR/fastpick.rs"; then
        log_pass "Geometry walk function found"
    else
        log_fail "Geometry walk function not found in fastpick.rs"
    fi
}

# Test 2: Verify NBSP normalization function
test_nbsp_normalization() {
    log_info "Testing NBSP normalization function..."

    if grep -q "fn normalize_whitespace" "$ROOT_DIR/fastpick.rs"; then
        log_pass "NBSP normalization function found"
    else
        log_fail "NBSP normalization function not found"
    fi

    # Check that u{00A0} is used for NBSP (in Rust, \u{00A0} is NBSP)
    if grep -q 'u{00A0}' "$ROOT_DIR/fastpick.rs"; then
        log_pass "NBSP character code correctly defined"
    else
        log_fail "NBSP character code not found"
    fi
}

# Test 3: Verify Real geometry fields in Node struct
test_real_geometry_fields() {
    log_info "Testing Node struct has real geometry fields..."

    if grep -q "real_x:" "$ROOT_DIR/fastpick.rs" && \
       grep -q "real_y:" "$ROOT_DIR/fastpick.rs" && \
       grep -q "real_w:" "$ROOT_DIR/fastpick.rs" && \
       grep -q "real_h:" "$ROOT_DIR/fastpick.rs"; then
        log_pass "Node struct has real geometry fields"
    else
        log_fail "Node struct missing real geometry fields"
    fi
}

# Test 4: Verify matches_contains uses normalize_whitespace
test_matches_uses_normalization() {
    log_info "Testing matches_contains uses normalization..."

    if grep -A 10 "fn matches_contains" "$ROOT_DIR/fastpick.rs" | grep -q "normalize_whitespace"; then
        log_pass "matches_contains uses normalize_whitespace"
    else
        log_fail "matches_contains does not use normalization"
    fi
}

# Test 5: Verify center function uses real geometry
test_center_uses_real_geometry() {
    log_info "Testing center function uses real geometry..."

    if grep -A 10 "fn center" "$ROOT_DIR/fastpick.rs" | grep -q "real_"; then
        log_pass "center function uses real geometry"
    else
        log_fail "center function does not use real geometry"
    fi
}

# Test 6: Verify Node initialization includes real geometry
test_node_initialization() {
    log_info "Testing Node initialization includes real geometry..."

    # Check that walk function calls ancestor_real_geometry
    if grep -A 30 "fn walk" "$ROOT_DIR/fastpick.rs" | grep -q "ancestor_real_geometry"; then
        log_pass "walk function calls ancestor_real_geometry"
    else
        log_fail "walk function doesn't call ancestor_real_geometry"
    fi
}

# Test 7: Verify Rust syntax is valid
test_rust_syntax() {
    log_info "Testing Rust syntax validity..."

    # Compile to metadata file in /tmp to check for errors
    if rustc --edition 2021 --emit=metadata "$ROOT_DIR/fastpick.rs" -o /tmp/fastpick_test.rmeta 2>/dev/null; then
        log_pass "Rust syntax is valid"
        # Clean up metadata file if created
        rm -f /tmp/fastpick_test.rmeta 2>/dev/null || true
    else
        log_fail "Rust syntax error in fastpick.rs"
    fi
}

# Test 8: Verify tests directory exists
test_tests_directory() {
    log_info "Testing tests directory structure..."

    if [ -d "$ROOT_DIR/tests" ]; then
        log_pass "tests directory exists"
    else
        log_fail "tests directory missing"
    fi

    if [ -f "$ROOT_DIR/tests/offline_tests.rs" ]; then
        log_pass "offline_tests.rs exists"
    else
        log_fail "offline_tests.rs missing"
    fi

    if [ -f "$ROOT_DIR/tests/fixtures/mod.rs" ]; then
        log_pass "test fixtures module exists"
    else
        log_fail "test fixtures module missing"
    fi
}

# Test 9: Verify docs directory and AX_LAYER.md
test_docs_exist() {
    log_info "Testing documentation..."

    if [ -d "$ROOT_DIR/docs" ]; then
        log_pass "docs directory exists"
    else
        log_fail "docs directory missing"
    fi

    if [ -f "$ROOT_DIR/docs/AX_LAYER.md" ]; then
        log_pass "AX_LAYER.md exists"
    else
        log_fail "AX_LAYER.md missing"
    fi
}

# Test 10: Verify --dry flag handling in press commands
test_dry_flag() {
    log_info "Testing --dry flag handling..."

    if grep -q 'dry' "$ROOT_DIR/fastpick.rs"; then
        log_pass "Dry flag handling present"
    else
        log_fail "Dry flag handling missing"
    fi
}

# Test 11: Verify duplicate label detection approach
test_duplicate_label_handling() {
    log_info "Testing duplicate label handling..."

    # Check that pick command handles duplicates by index
    if grep -A 30 '"pick"' "$ROOT_DIR/fastpick.rs" | grep -q "target - 1"; then
        log_pass "Pick command uses 1-based indexing for duplicates"
    else
        log_fail "Pick command indexing issue"
    fi
}

# Test 12: Verify geometry walk comment documents the issue
test_coordinate_gap_documented() {
    log_info "Testing coordinate gap issue is documented..."

    if grep -i "virtualized" "$ROOT_DIR/fastpick.rs" > /dev/null || \
       grep -i "coordinate" "$ROOT_DIR/fastpick.rs" > /dev/null; then
        log_pass "Coordinate gap documented in comments"
    else
        log_fail "Coordinate gap not documented"
    fi
}

# Test 13: compile and run the Rust unit tests with the pinned SDK.
# The default (newest) SDK's .tbd stubs break this linker — the same reason
# build.sh pins MacOSX15.4.sdk — so the test binary needs the same pin.
test_rust_unit_tests() {
    log_info "Compiling and running Rust unit tests (pinned SDK)..."
    SDK15=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk
    local out=/tmp/ugsot_offline_tests
    if [ -d "$SDK15" ] && \
       SDKROOT="$SDK15" rustc --edition 2021 --test "$ROOT_DIR/tests/offline_tests.rs" -o "$out" 2>/dev/null && \
       "$out" > /tmp/ugsot_unit_tests.out 2>&1; then
        log_pass "Rust unit tests compile and pass: $(grep 'test result' /tmp/ugsot_unit_tests.out | head -1)"
        rm -f "$out" /tmp/ugsot_unit_tests.out
    else
        log_fail "Rust unit tests failed to compile or pass"
    fi
}

# Run all tests
main() {
    echo "========================================"
    echo "ugsot-harness Offline Self-Test"
    echo "========================================"
    echo ""

    check_prereqs
    echo ""

    # Code structure tests
    test_geometry_walk_function
    test_nbsp_normalization
    test_real_geometry_fields
    test_matches_uses_normalization
    test_center_uses_real_geometry
    test_node_initialization
    test_dry_flag
    test_duplicate_label_handling
    test_coordinate_gap_documented

    echo ""

    # Test files and directories
    test_tests_directory
    test_docs_exist

    echo ""

    # Syntax validation
    test_rust_syntax

    echo ""

    # Logic tests (compile + run the Rust unit tests with the pinned SDK)
    test_rust_unit_tests

    echo ""
    echo "========================================"
    echo "Test Results: $PASS passed, $FAIL failed"
    echo "========================================"

    if [ $FAIL -gt 0 ]; then
        exit 1
    fi

    exit 0
}

main "$@"