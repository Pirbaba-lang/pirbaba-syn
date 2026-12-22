#!/bin/sh
# quote_compare.sh — Step 11 differential cases for
# parse_quote / custom_keyword / custom_punctuation.
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> \
#     sh scripts/quote_compare.sh
#
# Both binaries print the same case lines under
# --quote-cases (real syn parse_quote!/custom_keyword!/
# custom_punctuation! vs pirbaba-syn SynQuote/custom
# tokens); this script diffs them byte for byte and
# reports exact/divergent line counts. No allowlist.
set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
QUOTE_OUT=${QUOTE_OUT:-/tmp/quote-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "quote_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "quote_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "quote_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi

mkdir -p "$QUOTE_OUT" || exit 2

"$ORACLE" --quote-cases > "$QUOTE_OUT/oracle.txt" 2> "$QUOTE_OUT/oracle.err"
oracle_status=$?
"$PIRBABA_DUMP" --quote-cases > "$QUOTE_OUT/pirbaba.txt" 2> "$QUOTE_OUT/pirbaba.err"
pirbaba_status=$?

cat "$QUOTE_OUT/oracle.txt"
echo "----"
total=$(wc -l < "$QUOTE_OUT/oracle.txt" | tr -d ' ')
if [ "$oracle_status" -ne 0 ]; then
    echo "quote_compare: oracle exited $oracle_status" >&2
    cat "$QUOTE_OUT/oracle.err" >&2
    exit 1
fi
if [ "$pirbaba_status" -ne 0 ]; then
    echo "quote_compare: pirbaba dump exited $pirbaba_status" >&2
    cat "$QUOTE_OUT/pirbaba.err" >&2
    exit 1
fi
if cmp -s "$QUOTE_OUT/oracle.txt" "$QUOTE_OUT/pirbaba.txt"; then
    echo "quote cases: exact $total/$total divergent 0"
    exit 0
fi
echo "quote cases: DIVERGENT (oracle vs pirbaba)" >&2
diff -u "$QUOTE_OUT/oracle.txt" "$QUOTE_OUT/pirbaba.txt" >&2 || true
echo "quote cases: exact 0/$total divergent $total" >&2
exit 1
