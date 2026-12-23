#!/bin/sh
# step16_compare.sh — Step 16 differential: --step16-cases
# (strictness-remainder accept/reject cases) byte-for-byte.
# No allowlist: any divergence fails.
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> \
#     sh scripts/step16_compare.sh
set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
STEP16_OUT=${STEP16_OUT:-/tmp/step16-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "step16_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "step16_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "step16_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi

mkdir -p "$STEP16_OUT" || exit 2

"$ORACLE" --step16-cases > "$STEP16_OUT/oracle.txt" 2> "$STEP16_OUT/oracle.err"
oracle_status=$?
"$PIRBABA_DUMP" --step16-cases > "$STEP16_OUT/pirbaba.txt" 2> "$STEP16_OUT/pirbaba.err"
pirbaba_status=$?

total=$(wc -l < "$STEP16_OUT/oracle.txt" | tr -d ' ')
if [ "$oracle_status" -ne 0 ]; then
    echo "step16_compare: oracle exited $oracle_status" >&2
    cat "$STEP16_OUT/oracle.err" >&2
    exit 1
fi
if [ "$pirbaba_status" -ne 0 ]; then
    echo "step16_compare: pirbaba dump exited $pirbaba_status" >&2
    cat "$STEP16_OUT/pirbaba.err" >&2
    exit 1
fi
if cmp -s "$STEP16_OUT/oracle.txt" "$STEP16_OUT/pirbaba.txt"; then
    echo "step16 cases: exact $total/$total divergent 0"
else
    echo "step16 cases: DIVERGENT (oracle vs pirbaba)" >&2
    diff -u "$STEP16_OUT/oracle.txt" "$STEP16_OUT/pirbaba.txt" | head -n 120 >&2 || true
    echo "step16 cases: divergent (see diff)" >&2
    exit 1
fi
exit 0
