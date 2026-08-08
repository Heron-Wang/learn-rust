#!/bin/bash
# check-js-syntax.sh — Extract JS from index.html and verify syntax with node
# Returns 0 if OK, 1 if syntax error found
set -e

HTML_FILE="${1:-src/index.html}"

if [ ! -f "$HTML_FILE" ]; then
  echo "ERROR: $HTML_FILE not found"
  exit 1
fi

if ! command -v node &>/dev/null; then
  echo "WARN: node not found, skipping JS syntax check"
  exit 0
fi

TMPJS=$(mktemp /tmp/check-js-XXXXXX.js)
trap "rm -f $TMPJS" EXIT

# Extract <script> content from HTML
python3 -c "
import re, sys
with open('$HTML_FILE', 'r') as f:
    content = f.read()
m = re.search(r'<script>(.*?)</script>', content, re.DOTALL)
if not m:
    print('ERROR: no <script> tag found', file=sys.stderr)
    sys.exit(1)
with open('$TMPJS', 'w') as f:
    f.write(m.group(1))
" 2>/dev/null

if node --check "$TMPJS" 2>&1; then
  echo "JS syntax check: PASS"
  exit 0
else
  echo "JS syntax check: FAIL"
  exit 1
fi
