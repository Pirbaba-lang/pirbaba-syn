#!/bin/sh
# step15_compare.sh — Step 15 differential: --step15-cases
# (Unicode 16.0 XID boundary set, 3254 codepoints, plus
# 64 strictness accept/reject cases) byte-for-byte.
# No allowlist: any divergence fails.
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> \
#     sh scripts/step15_compare.sh
set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
STEP15_OUT=${STEP15_OUT:-/tmp/step15-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "step15_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "step15_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "step15_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi

mkdir -p "$STEP15_OUT" || exit 2

"$ORACLE" --step15-cases > "$STEP15_OUT/oracle.txt" 2> "$STEP15_OUT/oracle.err"
oracle_status=$?
"$PIRBABA_DUMP" --step15-cases > "$STEP15_OUT/pirbaba.txt" 2> "$STEP15_OUT/pirbaba.err"
pirbaba_status=$?

total=$(wc -l < "$STEP15_OUT/oracle.txt" | tr -d ' ')
if [ "$oracle_status" -ne 0 ]; then
    echo "step15_compare: oracle exited $oracle_status" >&2
    cat "$STEP15_OUT/oracle.err" >&2
    exit 1
fi
if [ "$pirbaba_status" -ne 0 ]; then
    echo "step15_compare: pirbaba dump exited $pirbaba_status" >&2
    cat "$STEP15_OUT/pirbaba.err" >&2
    exit 1
fi
if cmp -s "$STEP15_OUT/oracle.txt" "$STEP15_OUT/pirbaba.txt"; then
    echo "step15 cases: exact $total/$total divergent 0"
else
    echo "step15 cases: DIVERGENT (oracle vs pirbaba)" >&2
    diff -u "$STEP15_OUT/oracle.txt" "$STEP15_OUT/pirbaba.txt" | head -n 120 >&2 || true
    echo "step15 cases: divergent (see diff)" >&2
    exit 1
fi
exit 0
