# Pirbaba problems faced building pirbaba-syn

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat (queued; must not derail its current
priority); this repo never patches the compiler. All on
released Pirbaba **0.12.0** unless stated (0.13.0-dev is
unreleased and not depended on).

Inherited context from pirbaba-clap (already reported
there, not re-filed): CL1 no type alias (type names stay
English), CL36 ~512 impl-method cap (lean std imports),
CL45 `boraddo` contents unspecified (explicit zeroing).

## Step 1

No new compiler/stdlib problems hit while writing Step 1.
(CI green on commit c58a5da, run 50977552057, Pirbaba 0.12.0,
in-binary cases PASS 144/144; anything later steps surface
will be logged here as SY1... with a minimal repro before
the fix round.)

## Step 2

No new compiler/stdlib problems hit while writing Step 2
(structured Type/Path/Generics). CI green on commit
7994811, run 50979614197, Pirbaba 0.12.0, in-binary cases
PASS 323/323 (144 Step 1 regression + 179 new),
run_tests.sh 7/7. Two fix rounds were our own bugs, not
compiler problems: two immutable-variable assignments the
compiler correctly rejected, bool literals (`PANIC = false`)
not classified as assoc-const, and negative const defaults
printing `- 1` instead of `-1`.

## Step 3

No new compiler/stdlib problems hit while writing Step 3
(structured Expr/Stmt/Pat). CI green on commit 0760c83,
run 51020519043, Pirbaba 0.12.0, in-binary cases PASS
539/539 (323 Step 1+2 regression + 216 new),
run_tests.sh 9/9. Fix rounds were our own bugs, not
compiler problems: const-arg Expr overwriting the const
param's type node (now the spare node word), the variant
splitter counting discriminant `<<` as generic angles,
range parses consuming operators past the range end
(parser end limit added), and one test expectation updated
for canonical array-length printing (`{ 1 + 2 }`).

## Step 4

No new compiler/stdlib problems hit while writing Step 4
(literal values + structured UseTree). CI green on commit
b6f3d0c, run 51024051530, Pirbaba 0.12.0, in-binary cases
PASS 693/693 (539 Step 1-3 regression + 154 new),
run_tests.sh 11/11. Two fix rounds were our own bugs, not
compiler problems: `lekha` vs `&lekha` local annotations
(compiler correctly rejected), the float digit branch
catching `e`/`f` letters, an exponent-check error being
overwritten by the suffix default, and one wrong test
expectation (`\u{41_42}` is one codepoint, U+4142).

## Step 5

DIFF-RESULTS-PENDING
