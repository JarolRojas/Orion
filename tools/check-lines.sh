#!/usr/bin/env bash
set -euo pipefail

MAX_LINES="${1:-210}"
FAILED=0

while IFS= read -r -d '' file; do
    lines=$(wc -l < "$file")
    if (( lines > MAX_LINES )); then
        printf '[check-lines] FAIL: %s has %d lines (max %d)\n' "$file" "$lines" "$MAX_LINES" >&2
        FAILED=1
    fi
done < <(find src tests -type f -name '*.rs' -print0 2>/dev/null)

if (( FAILED != 0 )); then
    exit 1
fi

printf '[check-lines] OK: all .rs files <= %d lines\n' "$MAX_LINES"
