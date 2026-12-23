# Pirbaba problems faced building pirbaba-syn

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat (queued; must not derail its current
priority); this repo never patches the compiler. All on
released Pirbaba **0.12.0** for Steps 1-6 unless stated;
after the Step 6 close CI was re-pinned to released
**0.13.0** (floor 0.13) with an SY1 probe job, and after
Step 7 to released **0.13.1** (floor 0.13.1, SY1 fix
release; see the SY1 update below).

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

Differential harness vs real syn 3.0.10 (canonical dump
spec v1, byte-identical required; spec and normalizations
in `docs/DIFF.md`). Measured at Step 5 close (CI run
51036679086, commit 74844ab, both jobs green): corpus
91 files / 37,952 lines / 1,229,229 bytes (24 snippet
files + top-level `src/*.rs` of syn 3.0.10 / quote 1.0.47
/ proc-macro2 1.0.107 fetched in CI); exact 91,
allowlisted 0, divergent 0 (allowlist empty).
Progression: exact 24 / divergent 67 (51033137049) ->
67 / 24 (51034606427) -> 91 / 0. Regression:
`run_tests.sh` 11/11, in-binary cases PASS 757/757
(696 + 31 + 30). Exact-match on this corpus only, under
the documented dump normalizations — not full parity.
One new compiler problem this step: SY1 below. The rest
of the step's fix rounds were genuine pirbaba-syn bugs
found by the harness (listed in `CHANGELOG.md` 0.5.0 and
`docs/PARITY.md`), not compiler problems.

### SY1: compiler segfault building large consumer

- Version: Pirbaba 0.12.0 (released).
- Severity: high (no diagnostic; blocks the Step 5
  differential harness).
- Repro: checkout c9f0a3e..84494ba of this repo, then
  `cd tools/dump && pirbaba fetch && pirbaba build`.
  The compiler dies with SIGSEGV (exit 139, core dumped)
  and prints no diagnostic. Seen in CI run 51027842142:
  regression job green, differential job failed at this
  build step. Earlier runs of the same code failed with
  ordinary immutable-variable errors, so the compiler
  gets through at least part of checking before crashing.
- Expected: compile successfully, or fail with a
  positioned error.
- Actual: SIGSEGV, exit 139, no diagnostic.
- Size notes: tools/dump was a single main.prr of 2,259
  lines (2,281 with imports/header) on top of the syn
  library (~9.5k lines). The tests/cases binary (same
  library + ~1.4k-line test file) compiles fine, so the
  trigger may be per-file size rather than total program
  size; not isolated further (no local builds here, CI
  is the judge).
- Split outcome: splitting into local modules
  dump_core.prr (365 lines) / dump_expr.prr (1,227) /
  main.prr (721), code otherwise identical, reached a
  clean unknown-name error instead of the segfault:
  dump_stmt (in dump_expr) calls dump_item (then in
  main), and the name did not resolve. Adding
  `byabohar main;` to dump_expr.prr did NOT resolve it
  (CI run 51028625826) -- a circular import of the
  entry module does not make its functions visible for
  mutual recursion, at least on 0.12.0.
- Merge outcome: item/member/fn-input dumpers merged
  into dump_expr.prr (so dump_stmt and dump_item were
  in one module, 1,798 lines; main.prr kept only the
  header comment, imports and the `mul` entry), plus
  lean imports for CL36 method-cap hygiene (dump_core
  and dump_expr import only alloc/string/syn, dump_expr
  also dump_core; main imports alloc/io/string/file/
  env/syn plus both dump modules; vec/unicode/fs/
  process dropped everywhere, io/file/env dropped from
  core/expr after grep showed no direct identifier use
  there). The merged 1,798-line module segfaulted
  again (CI run 51029051113), so per-file size around
  ~1.8k lines still triggers it even with lean imports.
- Workaround now being tried: back to the 3-module
  split (dump_core.prr 358 lines / dump_expr.prr
  1,227 / main.prr 721, item dumpers in main), with
  the stmt->item cycle broken by a function-pointer
  callback instead of a circular import: dump_stmt
  calls an `item_fn: kaj(&bodlano nijlekha, songkhya,
  &SynItem) -> songkhya` parameter, threaded through
  every dump_expr function that can reach dump_stmt
  (dump_path, dump_type, dump_type_or_text,
  dump_generics, dump_expr, dump_pat, dump_stmt,
  dump_block, dump_attr); main passes its own
  dump_item as that callback. Lean imports kept.
  Code otherwise identical.
- Callback outcome: the 3-module callback version did
  NOT segfault (CI run 51029624854) -- it reached a
  clean borrow-check error instead: dump_expr.prr:56
  "use of moved value". A `kaj(...)` function-pointer
  parameter is move-only on 0.12.0, so threading it
  through dump_path/dump_type/... fails on the second
  use in the same function (unlike Rust fn pointers,
  which are Copy). Borrow workaround now applied: the
  9 item_fn parameters are
  `&kaj(&bodlano nijlekha, songkhya, &SynItem) ->
  songkhya`, internal call sites pass item_fn unchanged
  (reborrow), dump_stmt still calls
  `item_fn(out, depth + 1, &item)` (auto-deref call
  through the reference, unverified), and main.prr
  binds `dhoro item_cb: kaj(...) -> songkhya =
  dump_item;` once per caller function and passes
  `&item_cb` at all 30 call sites (no `&named_fn` or
  `&kaj(...)` usage exists in pirba examples/std to
  prove `&dump_item` valid; fn-value binding is the
  proven pattern, async_banglish.prr).
- Borrow outcome: the `&kaj(...)` parameter type is
  rejected on 0.12.0 -- CI run 51029981498 failed at
  dump_expr.prr:4:160 with "type mismatch" (the
  `item_fn: &kaj(...)` parameter of dump_path, the
  first of the 9). So a function-pointer callback can
  be neither threaded by value (move-only, run
  51029624854) nor by reference (type mismatch) on
  0.12.0; expected either form to work as in Rust
  (`fn` pointers are Copy, `&fn` is a plain reference).
- Raw-words workaround now applied: the callback is
  passed as two Copy `songkhya` words,
  `item_code`/`item_env`, threaded through the same 9
  dump_expr functions (107 internal call sites) and
  passed from main at 30 call sites. Each of main's 4
  caller functions extracts them once from a
  `kaj(...)` binding of dump_item via
  `kaj_code`/`kaj_poribesh` inside `onirapod` (the
  std/vec.prr pattern; neither builtin moves the fn
  value). dump_stmt's item case calls back through
  `thikana_dako4(item_code, item_env, ref_addr(out),
  depth + 1, ref_addr(&item))` inside `onirapod`
  (code + env + 3 args; `ref_addr(out)` /
  `ref_addr(&item)` follow std/crypto.prr usage).
- Raw-callback outcome: segfaulted again (CI run
  51030375363, exit 139 at the syn-dump build) once the
  checks passed -- so the callback form was not the
  trigger; total program/codegen size is (dump total
  ~2,330 lines + syn lib; the cases binary, lib +
  ~1,413-line test file, compiles). Shrink now applied:
  emit/begin helpers in dump_core.prr collapse every
  `ln + add/... + nl` header sequence (and `ln + add`
  prefixes before control flow) into one call, output
  byte-identical: 57 sequences collapsed, dump total
  2,331 -> 2,204 lines (dump_core 358 -> 371 with the
  helpers, dump_expr 1,234 -> 1,134, main 739 -> 699).
  Note the assumed pure `add`-only sequences barely
  exist -- real headers mix flag01/name_or_dash/
  vis_name/delim_name/hexslice, so the helpers match
  those shapes (emitf/emit2d/emitnv/...); emit1..emit4/
  emit2n are defined but have no call sites yet. The
  ~1,500-line target is not reachable by this collapse
  alone: what remains is dump logic statements
  (~1,030 `dhoro` bindings), control structure and
  comments, not header verbosity. CI verdict pending.
- Bisect outcome: stubbing the `dump_expr` body (the
  279-line function in dump_expr.prr) made syn-dump
  BUILD in CI run 51032432236 -- the oracle built, the
  corpus was fetched and the compare ran, failing only
  on the stub's divergences. So the `dump_expr` body
  size/shape triggers the segfault, and the
  oracle+compare pipeline itself is proven. (Other
  large functions in the same file, dump_path /
  dump_type / dump_generics at ~133-136 lines and
  dump_attr at 101, were present in that build.)
- Workaround now applied: `dump_expr` split into a
  thin dispatcher (71 lines; empty check, EXPR header
  with op/name/label extras, newline) plus
  dump_expr_a/b/c/d (36/84/80/42 lines) by variant
  group, each taking `kind` as a parameter and
  returning a `songkhya` handled flag (1 if it handled
  the kind, 0 otherwise); the dispatcher stops at the
  first handled and still returns 0 as before.
  `dump_pat` (151 lines) split the same way:
  dispatcher 30 lines (PAT header), dump_pat_a/b
  65/70 lines. Branch bodies moved unchanged (only
  first-branch headers and the handled-flag plumbing
  are new; string-literal multiset of dump_expr.prr
  verified unchanged), so output order and semantics
  are identical: header first, then children from
  exactly one sub-function. dump_expr.prr is now
  1,192 lines. CI verdict pending.
- Final status (Step 5 close): the split workaround is
  verified — CI run 51036679086 (commit 74844ab) is
  green on both jobs, with the differential compare at
  exact 91 / allowlisted 0 / divergent 0 and regression
  at `run_tests.sh` 11/11, cases PASS 757/757. Final
  dump sizes: dump_core.prr 402 lines, dump_expr.prr
  1,194, main.prr 710 (oracle 1,901 lines of Rust,
  library 9,643 lines). The workaround in full: split
  the large `dump_expr` (and `dump_pat`) into
  sub-functions, and break the stmt->item cycle with the
  raw code/env callback (`kaj_code`/`kaj_poribesh` +
  `thikana_dako4` inside `onirapod`), because a `kaj`
  function-pointer parameter is move-only on 0.12.0 and
  a `&kaj(...)` parameter type is rejected.
- **SY1 remains OPEN for the Pirbaba creator.** The
  workaround unblocks this repo; it does not fix the
  compiler. Still owed upstream: no segfault (a
  positioned diagnostic at worst) when compiling a
  large function like the original `dump_expr`, and
  ideally Rust-like `kaj` semantics (Copy function
  pointers, `&kaj` accepted) so the raw code/env
  callback is unnecessary.
- **Update (Step 7): SY1 fixed on pirbaba-lang main
  `24eac849`.** Root cause was else-if chain depth: a
  snapshot varcount array overwrote the assembler table
  pointer at depth 48 (not function size as such — the
  large `dump_expr` just had the deep chain). Released
  Pirbaba 0.13.0 still contains the bug, so the
  workaround (<90-line functions, shallow else-if
  chains, split dumpers, raw code/env callback) stays
  in shipped code until this repo re-pins to the fix
  release; only then is dropping it on the table.
- **Update (0.13.1 re-pin slice): SY1 fix released.**
  Pirbaba v0.13.1 (fresh-install gate passed, NOT 1.0)
  includes the else-if-depth fix. CI re-pinned
  0.13.0 -> 0.13.1 (floor 0.13.1, package 0.7.1) and the
  sy1-probe job now builds the **original unsplit
  shape**: one function, 40-branch `nahole jodi` chain
  over every Expr kind (683 lines), replacing the
  earlier sequential-`jodi` synthetic probe that never
  triggered the bug. Probe verdict (CI run
  51079536077, Pirbaba 0.13.1):
  `SY1_PROBE_RESULT=builds-and-runs pirbaba=0.13.1
  exit=0` — the original unsplit shape builds and runs
  on the fix release. All gates identical to the
  0.13.0 baseline (cases PASS 932/932, run_tests
  14/14, differential exact 95 / allowlisted 0 /
  divergent 0). The shipped split workaround
  in `tools/dump/dump_expr.prr` is **kept**
  (safe-but-deferred consolidation: refactor risk, no
  user-visible benefit). SY2 remains open (fix in
  flight on pirbaba-lang main, not in 0.13.1);
  define-callee-first workaround kept.

## Step 6

DeriveInput / split_for_impl on released Pirbaba 0.12.0.
New Pirbaba functions were kept small (SY1 workaround:
split functions, no large consumer function; the dump
tool gained 8 small derive functions and 3 call lines in
`dump_item`). No new compiler/stdlib problems hit while
writing Step 6. CI green on commit 5175a6a, run
51040911016, both jobs, Pirbaba 0.12.0 pinned:
in-binary cases PASS 846/846, `run_tests.sh` 12/12,
differential exact 94 / allowlisted 0 / divergent 0
(corpus 94 files / 38,153 lines / 1,232,687 bytes). The
first Step 6 run (51040543343, commit a176d31) was red
for our own bugs (where trailing comma, corpus precise
capturing in a where bound, one wrong test expectation)
and incidentally ran on Pirbaba 0.13.0, published
mid-step, because CI then installed the latest release;
CI was then pinned to 0.12.0 to finish Step 6 as
briefed. SY1 remains open upstream and is not re-filed.
Re-pin slice: CI floor/pin moved to Pirbaba 0.13.0 and
an `sy1-probe` job (not a gate) builds
`tools/sy1-probe/` — a synthetic ~530-line branch-heavy
recursive consumer function over `SynExpr`, the SY1
shape class — reporting `SY1_PROBE_RESULT`
(builds-and-runs / segfault 139 / diagnostic). Result
(CI run 51041835777, commit eb3a3e6, Pirbaba 0.13.0):
`SY1_PROBE_RESULT=builds-and-runs pirbaba=0.13.0
exit=0`, probe prints `sy1-probe ok`; required gates
unchanged (cases PASS 846/846, run_tests 12/12,
differential exact 94 / allowlisted 0 / divergent 0).
Caveat: the probe is a synthetic shape-class function,
not the exact original 279-line `dump_expr`, so SY1 is
not claimed fixed upstream on this evidence alone; the
<90-line workaround stays in shipped code regardless
until the creator chat rules. No new problems on
0.13.0. Inherited CL1/CL36/CL45 unchanged.

## Step 7

Visit event stream + fold subset. SY1 status changed
upstream: fixed on pirbaba-lang main `24eac849`
(else-if chain depth — snapshot varcount array
overwrote the assembler table pointer at depth 48;
see the SY1 update above). Released Pirbaba 0.13.0
still has the bug, so Step 7 code keeps the workaround
(small functions, shallow else-if) and this repo stays
pinned to 0.13.0 until the fix release ships and a
labelled re-pin slice moves the floor. No new
compiler/stdlib problems from the visit/fold work
itself; one candidate, SY2 below, surfaced in the
`SynVisit` impl method ordering. CI verdict (run
51056675219, commit f21327b, all three jobs green,
Pirbaba 0.13.0): in-binary cases PASS 932/932
(846 + 86), `run_tests.sh` 14/14, differential exact
95 / allowlisted 0 / divergent 0 (corpus 95 files /
38,440 lines / 1,239,955 bytes, VISIT section
included), library `src/lib.prr` 13,736 lines, SY1
probe builds-and-runs exit 0. Progression: compile
red 51050479602 (`sy_parse_attrs` arity) -> compile
red 51051680904 (`SynVisit` method order, SY2) ->
differential exact 63 / divergent 32 (51052033694) ->
94 / 1 (51055123940) -> 95 / 0 (51056675219).
Inherited CL1/CL36/CL45 unchanged.

### SY2 (candidate): later-defined impl method not callable from earlier method

- Version: Pirbaba 0.13.0 (released).
- Severity: low (positioned diagnostic, trivial
  workaround; no miscompilation seen).
- Evidence: CI run 51051680904, compile red with a
  trait/impl/method error at `src/lib.prr:13170` on
  `ami.text(i, out)` inside `SynVisit::name`, where
  `text` was defined later in the same `bastobayon
  SynVisit` block than `name`. Reordering the impl so
  `text` is defined before `name` made the same call
  compile (in place in shipped code, with a comment
  that `text()` must precede `name()`); the step then
  closed green on run 51056675219.
- Minimal repro sketch (not isolated locally; CI is
  the judge — candidate until the creator confirms
  this is unintended):

  ```pirbaba
  kathamo S { st: songkhya }
  bastobayon S {
    kaj name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul {
      ferot ami.text(i, out); // text defined below
    }
    kaj text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul {
      ferot sotto;
    }
  }
  ```

- Expected: a method resolves regardless of definition
  order within its impl block (Rust-like), or the
  order requirement is documented.
- Actual: trait/impl/method error at the `ami.text(...)`
  call when `text` is defined after `name`.
- Workaround: define the callee before the caller in
  the impl block. In place for `SynVisit`
  (`text()` before `name()`).

## Step 8

Meta structured parsing on Pirbaba 0.13.1 (re-pinned
before this step; SY1 fix release). No new
compiler/stdlib problems. SY2 workaround kept
(define-callee-first; fix in flight on pirbaba-lang
main, not in 0.13.1). SY1 split workaround kept
(safe-but-deferred; original unsplit shape proven
builds-and-runs on 0.13.1 in the re-pin slice).
Own bugs fixed in-step: moved-handle returns in the
LitStr::parse fns, doc attr-form detection
(`#[doc(hidden)]` / `#[doc(html_root_url = ...)]` are
Meta::List, not doc comments). CI green run
51083668424, commit fa8a299, all three jobs: cases
PASS 994/994, run_tests 15/15, differential exact 96 /
allowlisted 0 / divergent 0 (META subtree, corpus 96
files). Inherited CL1/CL36/CL45 unchanged.

## Step 9

Visit-mut/fold hooks, frontmatter, parse_nested_meta,
macro declarative on Pirbaba 0.13.1. No new
compiler/stdlib problems. Callback hooks use the
raw kaj_code/kaj_poribesh + thikana_dako4 path (kaj
params are move-only, &kaj rejected — known shape,
not re-filed). SY2 workaround kept; SY1 split
workaround kept deferred. Own bugs fixed in-step:
case-total declaration, macro verbatim vis tokens.
CI green run 51088546646, commit 4854932, all three
jobs: cases PASS 1057/1057, run_tests 16/16,
differential exact 98 / allowlisted 0 / divergent 0
(corpus 98 files / 38,532 lines, VISITMUT vs real
syn::visit_mut, frontmatter error parity snippet 30,
macro declarative snippet 31). Inherited
CL1/CL36/CL45 unchanged.

## Step 10

Corpus widening (serde_derive/heck/itoa/ryu/
unicode-ident/memchr) + seeded grammar/mutation
differential fuzz on Pirbaba 0.13.1. **No new
compiler/stdlib problems.** Every divergence was a
pirbaba-syn bug, a dump-spec gap, or a generator
artifact (see CHANGELOG 0.10.0 bug list); mutation
accept/reject mismatch (1236/2500, permissive
1235 / strict 1) is pirbaba-syn's documented
raw-fallback permissiveness, not a compiler issue.
SY1 split workaround kept deferred; SY2
define-callee-first workaround kept (fix not in
0.13.1). CI green run 51111121231, commit 222ab66,
all three jobs: cases 1074/1074, run_tests 16/16,
corpus exact 187/187 allowlisted 0, grammar fuzz
2500/2500 exact, mutation agree-accept divergent
0, crash 0. Inherited CL1/CL36/CL45 unchanged.

## Step 11

parse_quote/custom_keyword/custom_punctuation on
Pirbaba 0.13.1. **No new compiler/stdlib problems.**
The template/cursor handles are plain word buffers;
repetition expansion is token-level recursion over the
existing lexer. SY1 split workaround kept deferred;
SY2 define-callee-first kept (fix not in 0.13.1).
Inherited CL1/CL36/CL45 unchanged.

Inherited CL36 (~512 impl-method cap, misleading
trait/impl/method error) worsened in Step 11: first CI
run 51114561165 red at `input.remaining(...)` /
`input.eat_punct_text(...)` — the last-registered
methods — with the library at 492 impl methods plus
full std imports in consumers. Mitigation in-repo:
lean imports everywhere (lib: alloc/string/process;
demo/cases: alloc/io/string) and method trims
(per-kind bind methods folded into bind_as/
bind_list_as). Not re-filed as new; CL36 already with
the creator chat.

## Step 12 (2026-12-22): per-node hook registry

No new compiler/stdlib problems. The registry is a plain
word-buffer table (192 kind slots x code+env) with free
functions only: impl-method count 475 before and after,
so the inherited CL36 cap was not approached. SY1 split
workaround kept deferred; SY2 define-callee-first kept
(fix not in 0.13.1). Inherited CL1/CL36/CL45 unchanged.

## Step 13 (2026-12-23): 1.0 readiness audit

No new compiler/stdlib problems. Audit verdict NOT_READY
for 1.0 (docs/READINESS.md); compiler-owned blockers
restated for the creator chat: CL36 headroom is 37 impl
methods (475 library vs ~512 cap incl. std) which also
blocks completing 1:1:1 alias coverage (226 English free
functions vs 47 Banglish vs 35 Bangla), SY2 workaround
still shipped pending its fix release + re-pin, SY1 split
workaround kept deferred, prebuilt .prlib distribution
unproven for a 17,935-line library (CL51 class). Fresh-
install consumer proof added as a CI gate (clean HOME,
Pirbaba 0.13.1, path-dependency consumer).

## Step 14 (2026-12-23): blocker fix

No new compiler/stdlib problems at write time. All new
API is free functions (impl methods 475 -> 475, CL36
untouched). SY1 split workaround kept deferred; SY2
define-callee-first kept (fix not in 0.13.1). XID tables
are embedded data (Unicode 15.0 ranges, base36 chunks),
no Python in the repo. Library source size grows with
the tables + printer/clone/float layers — CL52-class
(~1 MB module source cap reported by pirbaba-clap) is
worth the creator chat's attention if a cap error ever
names this file; current size is recorded in the
Step 14 verdict: 19,908 lines / 850,674 bytes, no cap
error hit. One checked-arithmetic note: FNV-1a 64 hash
multiply traps on overflow, so the hash is FNV-1a 32
masked — a wrapping-multiply std/builtin would remove
that constraint.

## Step 15 (2026-12-23): Unicode 16 XID + strictness

No new compiler/stdlib problems. CL52: library is now
20,364 lines / 869,425 bytes in one module (cap ~1 MB
reported by pirbaba-clap); no split needed yet, headroom
~130 KB. CL36: impl methods 475 -> 475 (all Step 15 code
is free functions; SY2 define-callee-first kept, SY1
split kept deferred). XID tables regenerated outside the
repo with awk from UCD 16.0.0 DerivedCoreProperties.txt
(no Python in repo); generator verified byte-exact
against the shipped Unicode 15.0 tables first.

## Step 16 (2026-12-23): strictness remainder

No new compiler/stdlib problems. CL52: library is now
20,602 lines / 879,815 bytes in one module (cap ~1 MB
reported by pirbaba-clap); no split needed yet, headroom
~120 KB. CL36: impl methods 475 -> 475 (all Step 16 code
is free functions; SY2 define-callee-first kept, SY1
split kept deferred, sy1-probe builds-and-runs on
0.13.1). Mutation mismatch measured 0/2500 on four
seeds (docs/DIFF.md); no dogfood repro to file.

## Step 17 (2026-12-23): harder fuzz evidence

No new compiler/stdlib problems. CL52: library is now
20,833 lines / 892,053 bytes in one module (cap ~1 MB
reported by pirbaba-clap); no split needed yet, headroom
~108 KB. CL36: impl methods 475 -> 475 (all Step 17 code
is free functions; SY2 define-callee-first kept, SY1
split kept deferred, sy1-probe builds-and-runs on
0.13.1). Grammar exact 2500/2500 and mutation mismatch
0/2500 on ten seeds each (docs/DIFF.md); no dogfood
repro to file.
