#!/usr/bin/env bash
# AAA tests for sigmaos-debtap
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
bin="$here/sigmaos-debtap"

# Arrange / Act / Assert: bash syntax valid
bash -n "$bin"

# Arrange / Act / Assert: --help exits 0 and prints usage
out="$("$bin" --help)"
printf '%s' "$out" | grep -q "Usage: sigmaos-debtap"

# Arrange / Act / Assert: failure path on missing required argument
if "$bin" analyze >/dev/null 2>&1; then
    echo "FAIL: expected non-zero exit when package name is omitted" >&2
    exit 1
fi

echo "PASS: sigmaos-debtap tests"
