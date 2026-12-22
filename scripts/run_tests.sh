#!/bin/sh
# pirbaba-syn Steps 1-9 tests: build demo + in-binary cases,
# then assert stdout / exit codes.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
#        sh scripts/run_tests.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0

build_pkg() { # dir
  (cd "$1" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}
for pkg in examples/demo tests/cases; do
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg"
  else fail=$((fail+1)); echo "FAIL build $pkg"; fi
done

check() {
  name=$1; want=$2; out_sub=$3; err_sub=$4; shift 4
  set +e; "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?; set -e
  ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "$out_sub" != "-" ]; then grep -qF -- "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$err_sub" != "-" ]; then grep -qF -- "$err_sub" "$TMP/err" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

check "in-binary cases" 0 "PASS " - tests/cases/syn-cases
check "demo items"      0 "items: 4" - examples/demo/demo
check "demo struct"     0 "Struct Point members=2 attrs=2" - examples/demo/demo
check "demo tokens"     0 "tokens: let x = a :: b :: < T > (1) ;" - examples/demo/demo
check "demo type"       0 "type: HashMap<String, Vec<&'a mut [u8; 4]>>" - examples/demo/demo
check "demo expr"       0 "expr: match point { Point { x, y: 0 } => x + 1, _ => 0 }" - examples/demo/demo
check "demo block"      0 "block: { let total = values.iter().sum::<i32>(); total * 2 }" - examples/demo/demo
check "demo usetree"    0 "usetree: std::collections::{HashMap, BTreeMap as Map} flatten=2" - examples/demo/demo
check "demo lit"        0 "lit: 255 suffix=u8" - examples/demo/demo
check "demo derive"     0 "derive: Struct Pair derives=2 Debug,Clone impl=<'a, T: Clone> ty=<'a, T>" - examples/demo/demo
check "demo visit"      0 "visit: events=" - examples/demo/demo
check "demo fold"       0 "fold: total + total" - examples/demo/demo
check "demo meta"       0 "meta: cfg_attr items=2 gated derives=2" - examples/demo/demo
check "demo step9"      0 "step9: frontmatter=none macro=twice nested=3 mut=y + y" - examples/demo/demo
check "demo step11"     0 "step11: quote=let total: i32 = 40 + 2; kw=whatever punct=<=> rest=true" - examples/demo/demo
check "demo step12"     0 "step12: binary=2 fold=x * 42" - examples/demo/demo

echo "run_tests: $pass passed, $fail failed"
[ "$fail" = 0 ]
