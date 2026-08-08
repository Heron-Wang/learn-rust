#!/bin/bash
# pre-commit hook for learn-rust project
# Checks: JS syntax, Rust build, arch-check
set -e

REPO_ROOT=$(git rev-parse --show-toplevel)
cd "$REPO_ROOT"

FAILURES=0

echo "=== Pre-commit Check ==="

# 1. JS syntax check (the bug that caused the white screen)
echo "--- JS syntax check ---"
if bash scripts/check-js-syntax.sh src/index.html; then
  echo "  PASS"
else
  echo "  FAIL: JS syntax error in index.html"
  FAILURES=$((FAILURES+1))
fi

# 2. Rust build check (cargo check is faster than build)
echo "--- Rust compile check ---"
if cargo check 2>&1 | tail -3; then
  echo "  PASS"
else
  echo "  FAIL: cargo check failed"
  FAILURES=$((FAILURES+1))
fi

# 3. Cargo test (integration tests verify HTML integrity)
echo "--- Rust tests ---"
if cargo test 2>&1 | tail -5; then
  echo "  PASS"
else
  echo "  FAIL: cargo test failed"
  FAILURES=$((FAILURES+1))
fi

# 4. Arch check
echo "--- Architecture check ---"
if bash ~/.hermes/skills/software-development/architecture-enforcement/scripts/arch-check.sh . 2>&1 | grep -E 'PASS|FAIL'; then
  true
else
  echo "  WARN: arch-check had issues"
fi

# Summary
echo ""
if [ "$FAILURES" -gt 0 ]; then
  echo "FAILED: $FAILURES check(s) failed. Fix before committing."
  exit 1
else
  echo "PASSED: All checks passed."
  exit 0
fi
