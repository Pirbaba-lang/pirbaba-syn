#!/bin/sh
# hook_compare.sh — Step 12 differential cases for the
# per-node hook registry (SynHooks).
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> \
#     sh scripts/hook_compare.sh
#
# Both binaries print the same case lines under
# --hook-cases (real syn Visit/VisitMut/Fold per-node
# method overrides vs pirbaba-syn registry hooks); this
# script diffs them byte for byte and reports
# exact/divergent line counts. No allowlist.
# tokens); this script diffs them byte for byte and
# reports exact/divergent line counts. No allowlist.
set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
HOOK_OUT=${HOOK_OUT:-/tmp/hook-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "hook_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "hook_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "hook_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi

mkdir -p "$HOOK_OUT" || exit 2

"$ORACLE" --hook-cases > "$HOOK_OUT/oracle.txt" 2> "$HOOK_OUT/oracle.err"
oracle_status=$?
"$PIRBABA_DUMP" --hook-cases > "$HOOK_OUT/pirbaba.txt" 2> "$HOOK_OUT/pirbaba.err"
pirbaba_status=$?

cat "$HOOK_OUT/oracle.txt"
echo "----"
total=$(wc -l < "$HOOK_OUT/oracle.txt" | tr -d ' ')
if [ "$oracle_status" -ne 0 ]; then
    echo "hook_compare: oracle exited $oracle_status" >&2
    cat "$HOOK_OUT/oracle.err" >&2
    exit 1
fi
if [ "$pirbaba_status" -ne 0 ]; then
    echo "hook_compare: pirbaba dump exited $pirbaba_status" >&2
    cat "$HOOK_OUT/pirbaba.err" >&2
    exit 1
fi
if cmp -s "$HOOK_OUT/oracle.txt" "$HOOK_OUT/pirbaba.txt"; then
    echo "hook cases: exact $total/$total divergent 0"
    exit 0
fi
echo "hook cases: DIVERGENT (oracle vs pirbaba)" >&2
diff -u "$HOOK_OUT/oracle.txt" "$HOOK_OUT/pirbaba.txt" >&2 || true
echo "hook cases: exact 0/$total divergent $total" >&2
exit 1
