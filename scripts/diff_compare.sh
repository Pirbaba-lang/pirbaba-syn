#!/bin/sh
# diff_compare.sh — pirbaba-syn differential harness runner.
#
# Usage:
#   ORACLE=<syn-oracle binary> PIRBABA_DUMP=<syn-dump binary> \
#     sh scripts/diff_compare.sh <corpus-dir-or-file>...
#
# For every .rs file found under the given dirs/files (sorted,
# deterministic), run both dumpers, compare byte for byte, and
# classify: exact / allowlisted / divergent. Allowlist entries come
# from $ALLOWLIST (default: tools/allowlist.txt next to this repo):
# lines "<path-substring> <reason...>", # comments and blanks ignored.
# Per-file dumps are written to ${DIFF_OUT:-/tmp/diff-out} as
# <n>.oracle / <n>.pirbaba / <n>.path for post-mortem artifacts.
# Exit status: 0 if no non-allowlisted divergence, 1 otherwise,
# 2 on usage/setup error.

set -u

ORACLE=${ORACLE:-}
PIRBABA_DUMP=${PIRBABA_DUMP:-}
DIFF_OUT=${DIFF_OUT:-/tmp/diff-out}

if [ -z "$ORACLE" ] || [ -z "$PIRBABA_DUMP" ]; then
    echo "diff_compare: ORACLE and PIRBABA_DUMP env vars are required" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "diff_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi
if [ ! -x "$PIRBABA_DUMP" ]; then
    echo "diff_compare: PIRBABA_DUMP is not executable: $PIRBABA_DUMP" >&2
    exit 2
fi
if [ $# -eq 0 ]; then
    echo "usage: diff_compare.sh <corpus-dir-or-file>..." >&2
    exit 2
fi

# Default allowlist: tools/allowlist.txt relative to repo root
# (this script lives in scripts/).
if [ -z "${ALLOWLIST:-}" ]; then
    script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
    ALLOWLIST="$script_dir/../tools/allowlist.txt"
fi

mkdir -p "$DIFF_OUT" || exit 2

# Collect corpus files: dirs recurse for *.rs, files taken as-is.
# LC_ALL=C sort for deterministic order across machines.
file_list="$DIFF_OUT/files.txt"
: > "$file_list"
for arg in "$@"; do
    if [ -d "$arg" ]; then
        find "$arg" -type f -name '*.rs' >> "$file_list"
    elif [ -f "$arg" ]; then
        echo "$arg" >> "$file_list"
    else
        echo "diff_compare: no such file or dir: $arg" >&2
        exit 2
    fi
done
LC_ALL=C sort -u "$file_list" > "$file_list.sorted"
mv "$file_list.sorted" "$file_list"

# Read allowlist substrings (first field of non-comment lines).
allow_list="$DIFF_OUT/allowlist.txt"
: > "$allow_list"
if [ -f "$ALLOWLIST" ]; then
    while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in
            ''|'#'*) continue ;;
        esac
        # First whitespace-separated field is the substring.
        set -- $line
        [ $# -ge 1 ] && echo "$1" >> "$allow_list"
    done < "$ALLOWLIST"
fi

is_allowlisted() {
    # $1 = path; substring match against each allowlist entry.
    while IFS= read -r sub || [ -n "$sub" ]; do
        [ -n "$sub" ] || continue
        case "$1" in
            *"$sub"*) return 0 ;;
        esac
    done < "$allow_list"
    return 1
}

total=0
exact=0
allowlisted=0
divergent=0
corpus_lines=0
corpus_bytes=0
index=0

while IFS= read -r file || [ -n "$file" ]; do
    [ -n "$file" ] || continue
    total=$((total + 1))
    index=$((index + 1))
    lines=$(wc -l < "$file" | tr -d ' ')
    bytes=$(wc -c < "$file" | tr -d ' ')
    corpus_lines=$((corpus_lines + lines))
    corpus_bytes=$((corpus_bytes + bytes))

    oracle_out="$DIFF_OUT/$index.oracle"
    pirbaba_out="$DIFF_OUT/$index.pirbaba"
    echo "$file" > "$DIFF_OUT/$index.path"

    # A dumper crashing (nonzero exit) is a divergence, not a harness
    # failure: record its stderr in place of the dump so the diff
    # shows it. Exit 2 (IO/usage) from either side on a corpus file
    # that exists is likewise a bug in that dumper.
    "$ORACLE" "$file" < /dev/null > "$oracle_out" 2> "$oracle_out.err"
    oracle_status=$?
    if [ "$oracle_status" -ne 0 ]; then
        echo "ORACLE_EXIT_$oracle_status" >> "$oracle_out"
        cat "$oracle_out.err" >> "$oracle_out"
    fi
    "$PIRBABA_DUMP" "$file" < /dev/null > "$pirbaba_out" 2> "$pirbaba_out.err"
    pirbaba_status=$?
    if [ "$pirbaba_status" -ne 0 ]; then
        echo "PIRBABA_EXIT_$pirbaba_status" >> "$pirbaba_out"
        cat "$pirbaba_out.err" >> "$pirbaba_out"
    fi

    if cmp -s "$oracle_out" "$pirbaba_out"; then
        exact=$((exact + 1))
        echo "exact       $file"
    elif is_allowlisted "$file"; then
        allowlisted=$((allowlisted + 1))
        echo "allowlisted $file"
    else
        divergent=$((divergent + 1))
        echo "DIVERGENT   $file"
        # First 40 diff lines; diff exit 1 is expected here.
        diff -u "$oracle_out" "$pirbaba_out" 2>/dev/null | head -n 40 | sed 's/^/    /'
    fi
done < "$file_list"

echo "----"
echo "corpus: $total files, $corpus_lines lines, $corpus_bytes bytes"
echo "exact: $exact  allowlisted: $allowlisted  divergent: $divergent"
# Step 18: explicit differential-surface totals over the
# oracle dumps (byte-identical to pirbaba-syn on exact
# files): visit/visit-mut event totals, structured meta
# nodes, derive subtrees + extracted derive paths, attrs.
# Evidence numbers only; the byte compare above is the gate.
awk '
    $1 == "VISIT"    { split($2, a, "="); visit += a[2] }
    $1 == "VISITMUT" { split($2, a, "="); visitmut += a[2] }
    $1 == "META"     { meta++ }
    $1 == "META_ITEM" { metaitem++ }
    $1 == "DERIVE"   { derive++ }
    $1 == "DERIVE_PATH" { derivepath++ }
    $1 == "ATTR"     { attr++ }
    $1 == "ITEM"     { item++ }
    END {
        printf "surfaces: visit_events=%d visitmut_events=%d meta=%d meta_items=%d derive=%d derive_paths=%d attrs=%d items=%d\n", visit, visitmut, meta, metaitem, derive, derivepath, attr, item
    }
' "$DIFF_OUT"/*.oracle
echo "dumps: $DIFF_OUT"

if [ "$divergent" -gt 0 ]; then
    exit 1
fi
exit 0
