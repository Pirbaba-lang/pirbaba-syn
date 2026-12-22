#!/bin/sh
# Fresh-install consumer proof (Step 13 audit): copy the
# package (pirbaba.toml + src + licenses) and the consumer
# example into a scratch dir, point the consumer's path
# dependency at the copy, fetch + build + run with the
# Pirbaba binary CI installed in a clean HOME, and assert
# the exact output line. This is the downstream-consumer
# shape: no repo checkout state, no vendor/ or lockfile
# carried over.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path \
#        sh scripts/consumer_proof.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/syn-pkg/src" "$TMP/consumer"
cp pirbaba.toml LICENSE-MIT LICENSE-APACHE "$TMP/syn-pkg/"
cp src/lib.prr "$TMP/syn-pkg/src/"
cp examples/consumer/main.prr "$TMP/consumer/"
cat > "$TMP/consumer/pirbaba.toml" <<EOF
[package]
name = "consumer"
version = "0.1.0"
entry = "main.prr"
output = "consumer"

[dependencies]
syn = { path = "$TMP/syn-pkg" }
EOF
cd "$TMP/consumer"
"$PIRBABA" fetch
"$PIRBABA" build
out=$(./consumer)
echo "$out"
want="consumer: derive=Debug,Clone meta=2 quote=let total: i32 = 40 + 2; binary=2 fold=x * 42 print=pub fn add(a: i32) -> i32 { a } clone=1 xid=1"
if [ "$out" != "$want" ]; then
  echo "::error::consumer output mismatch"
  echo "want: $want"
  exit 1
fi
echo "CONSUMER_PROOF_RESULT=pass"
