#!/bin/sh
# fuzz_compare.sh — Step 10 differential fuzz runner.
#
# Usage:
#   ORACLE=<syn-oracle> PIRBABA_DUMP=<syn-dump> FUZZGEN=<syn-fuzzgen> \
#     sh scripts/fuzz_compare.sh [snippet-dir] [out-dir]
#
# Environment:
#   GRAMMAR_SEED (default 2026122201), GRAMMAR_COUNT (default 2500)
#   MUTATION_SEED (default 2026122202), MUTATION_COUNT (default 2500)
#   FUZZ_PROFILE legacy (default) or hard17 (Step 17)
#   MUTATION_MAX_MISMATCH optional hard gate (Step 17 sets 0)
#   FUZZ_TIMEOUT seconds per dumper invocation (default 2)
#
# Grammar gate: every generated file must be accepted by the oracle
# and produce a byte-identical dump on both sides. A both-reject
# grammar case is a generator artifact and also fails, so the
# generator cannot silently drift into invalid templates.
#
# Mutation gate: when both sides accept, dumps must be
# byte-identical; crashes and timeouts fail. Accept/reject
# mismatch is counted and reported, not gated. Step 15
# removed the item-layer raw fallbacks, so the mismatch
# rate dropped from 1236/2500 (seed 2026122202) to the
# measured remainder in docs/READINESS.md; the count by
# class (direction + mutation op + top-level item kinds
# of the accepting side) is printed at the end and is the
# regression signal. When both reject, error wording /
# token-error shape is not compared.
#
# The first 20 divergent cases per mode (40 mismatch
# samples) are copied with both dumps and a diff excerpt
# under <out-dir>/failures/ for CI artifacts.

set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
FUZZGEN=${FUZZGEN:-}
SNIPPET_DIR=${1:-tools/corpus/snippets}
OUT_DIR=${2:-/tmp/fuzz-out}
GRAMMAR_SEED=${GRAMMAR_SEED:-2026122201}
GRAMMAR_COUNT=${GRAMMAR_COUNT:-2500}
MUTATION_SEED=${MUTATION_SEED:-2026122202}
MUTATION_COUNT=${MUTATION_COUNT:-2500}
FUZZ_PROFILE=${FUZZ_PROFILE:-legacy}
MUTATION_MAX_MISMATCH=${MUTATION_MAX_MISMATCH:-}
FUZZ_TIMEOUT=${FUZZ_TIMEOUT:-2}

for tool in "$ORACLE" "$PIRBABA_DUMP" "$FUZZGEN"; do
    if [ -z "$tool" ] || [ ! -x "$tool" ]; then
        echo "fuzz_compare: ORACLE, PIRBABA_DUMP and FUZZGEN must be executable paths" >&2
        exit 2
    fi
done
if [ ! -d "$SNIPPET_DIR" ]; then
    echo "fuzz_compare: no such snippet dir: $SNIPPET_DIR" >&2
    exit 2
fi
if ! command -v timeout >/dev/null 2>&1; then
    echo "fuzz_compare: GNU timeout is required" >&2
    exit 2
fi

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/grammar" "$OUT_DIR/mutation" "$OUT_DIR/failures" || exit 2

"$FUZZGEN" grammar "$OUT_DIR/grammar" "$GRAMMAR_SEED" "$GRAMMAR_COUNT" "$FUZZ_PROFILE" || exit 2
"$FUZZGEN" mutation "$SNIPPET_DIR" "$OUT_DIR/mutation" "$MUTATION_SEED" "$MUTATION_COUNT" "$FUZZ_PROFILE" || exit 2
echo "fuzz profile=$FUZZ_PROFILE grammar_seed=$GRAMMAR_SEED mutation_seed=$MUTATION_SEED"
echo "grammar families:"
awk -F '\t' 'NR > 1 { count[$4]++ } END { for (family in count) print count[family], family }' \
    "$OUT_DIR/grammar/manifest.tsv" | LC_ALL=C sort -k2,2 | sed 's/^/  /'
echo "mutation operators:"
awk -F '\t' 'NR > 1 { count[$5]++ } END { for (op in count) print count[op], op }' \
    "$OUT_DIR/mutation/manifest.tsv" | LC_ALL=C sort -k2,2 | sed 's/^/  /'

# run_dump <binary> <file> <out>: echoes status; dump in <out>,
# stderr in <out>.err. Timeout status is 124 from GNU timeout.
run_dump() {
    timeout "$FUZZ_TIMEOUT" "$1" "$2" < /dev/null > "$3" 2> "$3.err"
    echo $?
}

# accepted <dump>: 0 when the dump encodes a parsed file.
accepted() {
    if grep -Eq '^(TOKEN_ERROR|FILE_ERROR)$' "$1"; then
        return 1
    fi
    return 0
}

save_failure() {
    # $1 mode, $2 index, $3 file, $4 oracle dump, $5 pirbaba dump
    mode=$1
    index=$2
    file=$3
    oracle_out=$4
    pirbaba_out=$5
    dest="$OUT_DIR/failures/$mode-$index"
    mkdir -p "$dest"
    cp "$file" "$dest/input.rs"
    cp "$oracle_out" "$dest/oracle.dump"
    cp "$pirbaba_out" "$dest/pirbaba.dump"
    cp "$oracle_out.err" "$dest/oracle.err" 2>/dev/null || true
    cp "$pirbaba_out.err" "$dest/pirbaba.err" 2>/dev/null || true
    diff -u "$oracle_out" "$pirbaba_out" > "$dest/diff.txt" 2>/dev/null || true
    echo "DIVERGENT $mode $file"
    head -n 30 "$dest/diff.txt" | sed 's/^/    /'
}

overall_status=0

# ---------------- grammar ----------------
grammar_total=0
grammar_exact=0
grammar_divergent=0
grammar_oracle_reject=0
grammar_pirbaba_reject=0
grammar_both_reject=0
grammar_crash=0
grammar_saved=0
grammar_saved_rej=0

for file in "$OUT_DIR"/grammar/grammar-*.rs; do
    [ -f "$file" ] || continue
    grammar_total=$((grammar_total + 1))
    oracle_out="$OUT_DIR/grammar.oracle"
    pirbaba_out="$OUT_DIR/grammar.pirbaba"
    oracle_status=$(run_dump "$ORACLE" "$file" "$oracle_out")
    pirbaba_status=$(run_dump "$PIRBABA_DUMP" "$file" "$pirbaba_out")

    if [ "$oracle_status" -ne 0 ] || [ "$pirbaba_status" -ne 0 ]; then
        grammar_crash=$((grammar_crash + 1))
        grammar_divergent=$((grammar_divergent + 1))
        echo "CRASH grammar $file oracle=$oracle_status pirbaba=$pirbaba_status"
        if [ "$grammar_saved" -lt 20 ]; then
            grammar_saved=$((grammar_saved + 1))
            save_failure grammar "$grammar_total" "$file" "$oracle_out" "$pirbaba_out"
        fi
        continue
    fi

    oracle_accept=1
    pirbaba_accept=1
    accepted "$oracle_out" || oracle_accept=0
    accepted "$pirbaba_out" || pirbaba_accept=0
    if [ "$oracle_accept" -eq 0 ]; then
        grammar_oracle_reject=$((grammar_oracle_reject + 1))
    fi
    if [ "$pirbaba_accept" -eq 0 ]; then
        grammar_pirbaba_reject=$((grammar_pirbaba_reject + 1))
    fi
    if [ "$oracle_accept" -eq 0 ] && [ "$pirbaba_accept" -eq 0 ]; then
        grammar_both_reject=$((grammar_both_reject + 1))
    fi

    if cmp -s "$oracle_out" "$pirbaba_out"; then
        grammar_exact=$((grammar_exact + 1))
    else
        grammar_divergent=$((grammar_divergent + 1))
        if [ "$oracle_accept" -eq 1 ] && [ "$pirbaba_accept" -eq 1 ] && [ "$grammar_saved" -lt 20 ]; then
            grammar_saved=$((grammar_saved + 1))
            save_failure grammar "$grammar_total" "$file" "$oracle_out" "$pirbaba_out"
        elif [ "$grammar_saved_rej" -lt 10 ]; then
            grammar_saved_rej=$((grammar_saved_rej + 1))
            save_failure grammar-reject "$grammar_total" "$file" "$oracle_out" "$pirbaba_out"
        else
            echo "DIVERGENT grammar $file"
        fi
    fi
done

echo "grammar: profile=$FUZZ_PROFILE seed=$GRAMMAR_SEED total=$grammar_total exact=$grammar_exact divergent=$grammar_divergent oracle_reject=$grammar_oracle_reject pirbaba_reject=$grammar_pirbaba_reject both_reject=$grammar_both_reject crash=$grammar_crash"
if [ "$grammar_total" -ne "$GRAMMAR_COUNT" ] || [ "$grammar_divergent" -ne 0 ] || [ "$grammar_oracle_reject" -ne 0 ] || [ "$grammar_crash" -ne 0 ]; then
    overall_status=1
fi

# ---------------- mutation ----------------
mutation_total=0
mutation_agree_accept_exact=0
mutation_agree_accept_divergent=0
mutation_agree_reject=0
mutation_mismatch=0
mutation_mismatch_permissive=0
mutation_mismatch_strict=0
mutation_crash=0
mutation_saved=0
mutation_mismatch_saved=0

for file in "$OUT_DIR"/mutation/mutation-*.rs; do
    [ -f "$file" ] || continue
    mutation_total=$((mutation_total + 1))
    oracle_out="$OUT_DIR/mutation.oracle"
    pirbaba_out="$OUT_DIR/mutation.pirbaba"
    oracle_status=$(run_dump "$ORACLE" "$file" "$oracle_out")
    pirbaba_status=$(run_dump "$PIRBABA_DUMP" "$file" "$pirbaba_out")

    if [ "$oracle_status" -ne 0 ] || [ "$pirbaba_status" -ne 0 ]; then
        mutation_crash=$((mutation_crash + 1))
        echo "CRASH mutation $file oracle=$oracle_status pirbaba=$pirbaba_status"
        if [ "$mutation_saved" -lt 20 ]; then
            mutation_saved=$((mutation_saved + 1))
            save_failure mutation "$mutation_total" "$file" "$oracle_out" "$pirbaba_out"
        fi
        continue
    fi

    oracle_accept=1
    pirbaba_accept=1
    accepted "$oracle_out" || oracle_accept=0
    accepted "$pirbaba_out" || pirbaba_accept=0

    if [ "$oracle_accept" -ne "$pirbaba_accept" ]; then
        mutation_mismatch=$((mutation_mismatch + 1))
        if [ "$oracle_accept" -eq 0 ]; then
            mutation_mismatch_permissive=$((mutation_mismatch_permissive + 1))
            direction=permissive
            accept_dump=$pirbaba_out
        else
            mutation_mismatch_strict=$((mutation_mismatch_strict + 1))
            direction=strict
            accept_dump=$oracle_out
        fi
        base=$(basename "$file")
        op=$(awk -F '\t' -v n="$base" '$1 == n { print $5; exit }' "$OUT_DIR/mutation/manifest.tsv")
        # Step 16: full manifest row per mismatch (source
        # snippet, token index, old -> new) so each remainder
        # construct is identifiable from the CI log alone.
        detail=$(awk -F '\t' -v n="$base" '$1 == n { printf "src=%s tok=%s old=[%s] new=[%s]", $4, $6, $7, $8; exit }' "$OUT_DIR/mutation/manifest.tsv")
        echo "MISMATCH $direction file=$base op=${op:-?} $detail"
        kinds=$(sed -n 's/^  ITEM \([A-Za-z]*\) .*/\1/p' "$accept_dump" | paste -sd, -)
        echo "$direction op=${op:-?} kinds=${kinds:-none}" >> "$OUT_DIR/mismatch-classes.txt"
        if [ "$mutation_mismatch_saved" -lt 40 ]; then
            mutation_mismatch_saved=$((mutation_mismatch_saved + 1))
            save_failure mutation-mismatch "$mutation_total" "$file" "$oracle_out" "$pirbaba_out"
        fi
    elif [ "$oracle_accept" -eq 0 ]; then
        mutation_agree_reject=$((mutation_agree_reject + 1))
    elif cmp -s "$oracle_out" "$pirbaba_out"; then
        mutation_agree_accept_exact=$((mutation_agree_accept_exact + 1))
    else
        mutation_agree_accept_divergent=$((mutation_agree_accept_divergent + 1))
        if [ "$mutation_saved" -lt 20 ]; then
            mutation_saved=$((mutation_saved + 1))
            save_failure mutation "$mutation_total" "$file" "$oracle_out" "$pirbaba_out"
        else
            echo "DIVERGENT mutation $file"
        fi
    fi
done

echo "mutation: profile=$FUZZ_PROFILE seed=$MUTATION_SEED total=$mutation_total agree_accept_exact=$mutation_agree_accept_exact agree_accept_divergent=$mutation_agree_accept_divergent agree_reject=$mutation_agree_reject mismatch=$mutation_mismatch mismatch_permissive=$mutation_mismatch_permissive mismatch_strict=$mutation_mismatch_strict crash=$mutation_crash"
if [ -f "$OUT_DIR/mismatch-classes.txt" ]; then
    echo "mutation mismatch classes (count direction op kinds):"
    sort "$OUT_DIR/mismatch-classes.txt" | uniq -c | sort -rn | sed 's/^/  /'
fi
if [ "$mutation_total" -ne "$MUTATION_COUNT" ] || [ "$mutation_agree_accept_divergent" -ne 0 ] || [ "$mutation_crash" -ne 0 ]; then
    overall_status=1
fi
if [ -n "$MUTATION_MAX_MISMATCH" ] && [ "$mutation_mismatch" -gt "$MUTATION_MAX_MISMATCH" ]; then
    echo "mutation mismatch gate failed: mismatch=$mutation_mismatch max=$MUTATION_MAX_MISMATCH"
    overall_status=1
fi

echo "fuzz dumps/failures: $OUT_DIR"
exit "$overall_status"
