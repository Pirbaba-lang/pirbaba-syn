#!/bin/sh
# step14_compare.sh — Step 14 blocker-fix differential:
# --step14-cases (print/roundtrip/attr/eq/float/xid)
# byte-for-byte, plus --print-file canonical-print
# comparison over every .rs file under the given corpus
# dirs/files (token-leaf normalization, docs/DIFF.md).
# No allowlist: any divergence fails.
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> \
#     sh scripts/step14_compare.sh [corpus-dir-or-file...]
set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
STEP14_OUT=${STEP14_OUT:-/tmp/step14-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "step14_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "step14_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "step14_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi

mkdir -p "$STEP14_OUT" || exit 2

"$ORACLE" --step14-cases > "$STEP14_OUT/oracle.txt" 2> "$STEP14_OUT/oracle.err"
oracle_status=$?
"$PIRBABA_DUMP" --step14-cases > "$STEP14_OUT/pirbaba.txt" 2> "$STEP14_OUT/pirbaba.err"
pirbaba_status=$?

total=$(wc -l < "$STEP14_OUT/oracle.txt" | tr -d ' ')
if [ "$oracle_status" -ne 0 ]; then
    echo "step14_compare: oracle exited $oracle_status" >&2
    cat "$STEP14_OUT/oracle.err" >&2
    exit 1
fi
if [ "$pirbaba_status" -ne 0 ]; then
    echo "step14_compare: pirbaba dump exited $pirbaba_status" >&2
    cat "$STEP14_OUT/pirbaba.err" >&2
    exit 1
fi
if cmp -s "$STEP14_OUT/oracle.txt" "$STEP14_OUT/pirbaba.txt"; then
    echo "step14 cases: exact $total/$total divergent 0"
else
    echo "step14 cases: DIVERGENT (oracle vs pirbaba)" >&2
    diff -u "$STEP14_OUT/oracle.txt" "$STEP14_OUT/pirbaba.txt" >&2 || true
    echo "step14 cases: divergent (see diff)" >&2
    exit 1
fi

if [ $# -eq 0 ]; then
    exit 0
fi

file_list="$STEP14_OUT/files.txt"
: > "$file_list"
for arg in "$@"; do
    if [ -d "$arg" ]; then
        find "$arg" -type f -name '*.rs' >> "$file_list"
    elif [ -f "$arg" ]; then
        echo "$arg" >> "$file_list"
    else
        echo "step14_compare: no such file or dir: $arg" >&2
        exit 2
    fi
done
LC_ALL=C sort -u "$file_list" > "$file_list.sorted"
mv "$file_list.sorted" "$file_list"

exact=0
divergent=0
n=0
while IFS= read -r f; do
    n=$((n + 1))
    "$ORACLE" --print-file "$f" > "$STEP14_OUT/$n.oracle" 2> "$STEP14_OUT/$n.oracle.err"
    "$PIRBABA_DUMP" --print-file "$f" > "$STEP14_OUT/$n.pirbaba" 2> "$STEP14_OUT/$n.pirbaba.err"
    if cmp -s "$STEP14_OUT/$n.oracle" "$STEP14_OUT/$n.pirbaba"; then
        exact=$((exact + 1))
    else
        divergent=$((divergent + 1))
        echo "$f" > "$STEP14_OUT/$n.path"
        echo "print-file DIVERGENT: $f" >&2
    fi
done < "$file_list"

echo "print-file corpus: exact $exact/$n divergent $divergent"
if [ "$divergent" -ne 0 ]; then
    exit 1
fi
exit 0
