# Changelog

## 0.16.0 — Step 17: harder fuzz evidence (2026-12-23)

Acceptance changes found by the harder fuzz profile;
impl methods 475 -> 475 (CL36 untouched, all new code
is free functions, no new public API). Library 20,833
lines / 892,053 bytes (CL52 ~1 MB cap, ~108 KB
headroom, no split).

- Evidence: six fresh hard17 grammar + mutation seed
  rounds (twelve rotating grammar families, ten
  rotating mutation operators, 2500 files each, hard17
  mismatch gated at zero) on top of the four legacy
  rounds: grammar exact **2500/2500 on all ten seeds**
  (25,000 files), mutation mismatch **0/2500 on all
  ten seeds** (25,000 files; agree-accept exact 3,497,
  agree-reject 21,503, divergent 0, crash 0). Parity
  claimed seed-scoped only. CI run 51270231641, all 4
  jobs green on Pirbaba 0.13.1; corpus/print 187/187,
  quote 30/30, hooks 16/16, in-binary cases 1328/1328
  (45 new Step 17 regressions).
- Loosened to syn: late where clause after assoc-type/
  alias target; const/default-const impl/trait/auto
  trait as Item::Verbatim; structured auto/unsafe-auto
  trait; bare struct-literal `..` rest; definition-less
  type as Verbatim (trait/foreign stay structured);
  empty lifetime-parameter bounds; async/const extern
  fn; while-let match call trailer.
- Tightened to syn: duplicate/out-of-order item
  modifiers (duplicated extern ABI previously aliased
  the mut flag); let-else trailing-brace init;
  async/~const bounds; non-member items inside
  impl/trait; variadic tail without a preceding comma;
  keyword macro-invocation names; Fn-sugar paren args
  on lone keyword segments; non-index field-member
  literals.
- Dump/visit normalization: empty `<> where` generics
  omitted; struct `rest=` keys off the rest expression;
  verbatim items carry only token detail; trailing `+`
  bounds retained; `#[doc = 1]` visit literal kind;
  named-variadic visit shape.

## 0.15.0 — Step 16: strictness remainder (2026-12-23)

BREAKING acceptance changes are the point of this step:
permissive acceptances now reject and measured syn
quirks that were wrongly rejected now accept, matching
syn 3.0.10. Impl methods 475 -> 475 (CL36 untouched;
all new code is free functions, no new public API).
Library 20,602 lines / 879,815 bytes (CL52 ~1 MB cap,
~120 KB headroom, no split).

- Mutation accept/reject mismatch is now **0 on all
  four measured seeds** (2500 files each, crash 0,
  agree-accept divergent 0): seed 2026122202
  **22 -> 0** (agree-accept exact 456, agree-reject
  2044), seed 2026122302 **35 -> 0** (403 / 2097),
  fresh seed 2026122402 **27 -> 0** (419 / 2081;
  probe-measured), fresh seed 2026122502 **3 -> 0**
  (436 / 2064; first full measurement). Parity is
  claimed seed-scoped only, not universally.
- Tightened (permissive -> reject): stray/duplicate
  semicolons after items/members; keyword field/method
  names (`.await` and raw idents stay legal);
  array/repeat/const-arg length junk; bare-type fn
  inputs and receiver junk (pre-2018 `Ident<...>`
  fn-arg hack kept); keyword path-segment generic/
  turbofish arguments (`crate<String>`); qualified-path
  double colon (`<T>:::x`); malformed `for<...>` binder
  fallthrough; tuple-type missing comma; match-arm
  missing comma (block-like bodies exempt, as upstream);
  slice-pattern half-open ranges; closure-opener junk;
  let-statement or-pattern; fn-pointer keyword arg names
  and non-string ABI; closed range with no end
  (`x ..=`).
- Loosened to measured syn quirks (strict -> accept):
  restricted visibility leading colon
  (`pub(in ::shapes)`); binding named `self`
  (`let mut self`); empty bounds in generic params,
  where predicates, assoc constraints and assoc types
  (`T: = u8`, `where Self: ,`, `type Pair: where;`);
  obsolete closed range pattern (`value ... 9`);
  `static NAME = expr;` and const/static with no
  initializer as Item::Verbatim (item context only;
  trait/foreign members unchanged); `gen` as a meta
  path segment (`cfg_attr(.., gen(transparent))`).
- Grammar fresh seed 2026122401 found a valid-input
  divergence: precise-capture bounds after a bare-fn
  return were merged into the return type. Bare-fn
  output is now without-plus, as upstream
  (`impl Fn() -> fn() -> u8 + Send + use<'a>`).
  Grammar fuzz exact 2500/2500 on all four seeds
  (2026122201, 2026122301, 2026122401, 2026122501).
- Harness: per-mismatch manifest detail in CI logs
  (direction/file/op/source/token/old->new), two fresh
  grammar+mutation seed rounds in CI, step16
  differential cases exact 66/66 (65 accept/reject
  cases + header). Corpus/print 187/187, step15
  3319/3319, step14 463/463, quote 30/30, hooks 16/16,
  in-binary cases 1283/1283 held.

## 0.14.0 — Step 15: Unicode 16.0 XID + strictness (2026-12-23)

BREAKING acceptance changes are the point of this step:
invalid input that used to parse via raw fallbacks now
rejects with positioned errors, matching syn. Impl
methods 475 -> 475 (CL36 untouched; all new code is
free functions, no new public API).

- Unicode 16.0 XID: XID_Start 684 ranges / 141,246
  codepoints, XID_Continue 800 ranges / 144,522
  codepoints (was Unicode 15.0: 666/775 ranges).
  16.0-only codepoints now accept as ident start/
  continue. Differential: every 16.0 range boundary
  +/-1 (3254 codepoints incl. Rust continue
  exceptions) exact vs unicode-ident 1.0.18. The
  oracle lockfile had drifted to unicode-ident 1.0.27
  (Unicode 18.0); it is now pinned `=1.0.18`
  (Unicode 16.0) so the differential is honest.
  Lexer also skips Unicode White_Space + LRM/RLM like
  proc-macro2 (measured U+1680, U+200E).
- Strictness: item-layer raw fallbacks removed.
  Keyword names reject (raw `r#kw` still legal;
  contextual `gen`/`union`/`auto`/`default`/`safe`/
  `raw` still legal names); attribute meta and
  restricted visibility validated (`pub(foo)`
  rejects); generics/where/use-tree/fn-inputs/members
  structured-or-error; enum/struct/union body shapes,
  impl/trait/type/const/static/macro/extern shapes
  validated; modifier order and misuse reject
  (`extern "C" unsafe fn`, `default struct`,
  `async struct`, `pub impl`, `pub macro`); use-tree
  keyword segments/rename targets reject; variadic
  fn inputs structured (comma-count fallback gone).
  Measured syn quirks kept: variant visibility parses
  and is discarded, LifetimeParam keyword lifetimes
  accept (parse_any), `$crate::` item macro rejects,
  nameless `macro_rules! { }` accepts.
- Mutation mismatch seed 2026122202: **1236 -> 22**
  (permissive 1235 -> 22, strict 1 -> 0); fresh seed
  2026122302 mismatch **35** (permissive 32, strict
  3). Accept/reject parity NOT claimed. Remainder
  classes in docs/DIFF.md.
- Also fixed from fresh-seed fuzz: ItemMacro optional
  ident retained, angle/paren argument trailing
  commas retained for print/dump.

## 0.13.0 — Step 14: blocker fix (2026-12-23)

Fixes every pirbaba-syn-fixable blocker from the Step 13
NOT_READY audit; verdict remains NOT_READY (user/compiler
blockers unchanged, docs/READINESS.md). Impl methods
475 -> 475 (CL36 untouched; all new API is free
functions, +100 `syn_*`, +2 Bangla).

- Item/file canonical printer: `syn_item_print` /
  `syn_file_print` (+ Banglish/Bangla aliases) for all
  16 item kinds from the structured AST, roundtrip
  reparse-stable; node attrs print in place (expr/pat/
  type/stmt/arm/field/input), inner attrs inside their
  body (body inner attrs now parse + retain, merged
  into item attrs like upstream). Differential vs
  oracle quote::ToTokens, token-leaf normalized
  (spacing/jointness erased, trailing comma before a
  closing delimiter dropped, doc attrs collapsed):
  30 print cases + corpus-wide print-file over the
  snippet + real-crate corpus. PARTIAL remainders:
  fn-body token-text fallback prints `{}`, macro_rules
  semi token not retained.
- Node attr retention: arm/field-expr/field-pat/
  fn-input/item-inner accessors
  (`syn_expr_arm_attr*`, `syn_expr_field_attr*`,
  `syn_pat_field_attr*`, `syn_item_input_attr*`,
  `syn_item_inner_attr*`) over the retained records +
  structured meta; differential ATTR cases exact.
- Clone/eq/hash/Debug free functions for 16 handles
  (`syn_<h>_clone/eq/eq_spans/hash/debug`): deep clone
  via print+reparse (spans reset), structural eq over
  a deterministic Debug-style dump, FNV-1a hash (eq
  implies equal hash). Differential eq/hash/clone
  relations vs upstream extra-traits.
- Correctly-rounded float parsing: exact rational
  decimal->f64/f32 (long digits + sticky, subnormals,
  halfway-to-even, overflow infinity);
  `syn_lit_parse_f64_bits` / `syn_lit_parse_f32_bits`.
  Bit-exact vs Rust parse on 24 measured reprs + 200
  f64 / 100 f32 fuzz-digit reprs.
- XID validation: embedded Unicode 15.0 XID_Start
  (666 ranges) / XID_Continue (775 ranges) tables,
  binary searched; lexer validates idents, lifetimes,
  raw idents, literal suffixes; invalid UTF-8 is a
  tokenize error. `syn_is_xid_start/continue`,
  `syn_ident_is_valid`. Upstream unicode-ident 1.0.18
  carries Unicode 16.0 — 16.0-only codepoints are the
  documented remainder. Differential accept/reject on
  34 generated codepoints vs syn Ident parsing.
- Per-function API reference: docs/API.md lists
  1348/1348 public entry points.
- `unsafe mod` now parses as a mod item (was verbatim).
- In-binary cases 1182 -> 1239 (+57); consumer proof
  extended with print/clone/XID output.

## 0.12.1 — Step 13: 1.0 readiness audit (2026-12-23)

- Audit only, no library behaviour change. Verdict
  **NOT_READY for 1.0** (docs/READINESS.md): blockers are
  distribution (no registry publish/signing), unfrozen API
  with partial 1:1:1 alias coverage (226 English `syn_*`
  free functions vs 47 Banglish vs 35 Bangla; 475 mostly
  English impl methods; 484 constants), and compiler-owned
  limits in the consumer path (CL36 headroom 37 methods,
  SY2 workaround, prebuilt .prlib unproven at this size).
- Fresh-install consumer proof added: `examples/consumer`
  (derive+meta+quote+hooks), `scripts/consumer_proof.sh`,
  `consumer-proof` CI job (clean HOME, released Pirbaba
  0.13.1, exact output asserted).
- Audit fixes: stale PARITY/API/lib headers, README
  quickstart lean imports (was 9 std modules against its
  own CL36 warning), NOTICE attribution file.

## 0.12.0 — Step 12: per-node hook registry (2026-12-22)

- `SynHooks` registry table: upstream's per-node
  traversal methods (Visit 189, VisitMut 190, Fold 191)
  as one callback per kind id, registered by
  `SYN_VISIT_*` constant (1..189), `SYN_HOOK_ATTRIBUTES`
  (190, mut/fold), `SYN_HOOK_VEC` (191, fold), catch-all
  0, or upstream method name (`visit_expr_binary`,
  `visit_ident_mut`, `fold_lit_int`, bare suffix) via
  `syn_hooks_on` / `syn_hooks_on_name`; kind<->name
  table exposed (`syn_hook_method_name`,
  `syn_hook_kind_from_name`). Same-kind re-register
  replaces; off/has/count/clear/fired/edits accessors.
  Zero new impl methods (475 before and after, CL36).
- Visit dispatch over the event stream
  (`syn_hooks_run_visit`, `syn_hooks_visit_file/expr`):
  pre-order firing, SKIP prunes, STOP/ERROR extensions.
- Visit-mut/fold dispatch
  (`syn_hooks_visit_mut_*`, `syn_hooks_fold_*` for
  file/expr/pat/type/path/derive_input/meta): node phase
  over the event stream with source-range REPLACE/REMOVE
  edits (outermost wins, Attributes hook once per
  attribute list), then token phase for
  Ident/Lifetime/Lit kinds/TokenStream/doc/punctuation;
  reprint+reparse validation, edits counted.
  Deviations: registry vs trait methods, source-range
  surgery vs AST substitution, node hooks before token
  hooks, Vec registrable but never fires, meta entry
  token-phase only, macro tokens walked.
- Differential: 16 hook cases vs real syn per-node
  overrides (`--hook-cases` on both dumpers,
  `scripts/hook_compare.sh`, no allowlist) in the CI
  differential job; corpus/fuzz/quote gates unchanged.
- +48 in-binary cases (1134 -> 1182), demo step12 line
  (run_tests 17 -> 18 checks).

## 0.11.0 — Step 11: parse_quote / custom tokens (2026-12-22)

- `SynQuote` template handle, the runtime equivalent of
  syn `parse_quote!` / `parse_quote_spanned!` over
  quote interpolation: `#name` scalar placeholders and
  repetition `#(#items),*` / `;*` / `*` / `+` / `?`
  (one-punct-token separator, scalar repeated per
  iteration, mismatched list lengths rejected). Typed
  bindings (`bind_as`/`bind_list_as` with
  SYN_QUOTE_BIND_* kinds, `bind_list_empty`) validated
  by parsing; `render` is
  the quote! equivalent; parse-as covers expr, type,
  pat, path, generics, bound, stmt, block, lit, meta,
  attribute, use-tree, derive-input, file and item
  (exactly one), plus `syn_parse_quote_as` selector form
  with canonical token-normalized print. Deviations:
  parse failure is a positioned `SynError`, never
  upstream's panic; binding values are token text;
  nested repetition rejected; unused bindings allowed
  and counted; spanned form shifts error line/col only.
- `SynCustomKeyword` / `SynCustomPunctuation` handles
  over a `SynParseInput` token cursor, mirroring
  `custom_keyword!` / `custom_punctuation!`: exact-ident
  keyword peek/peek2/parse (raw `r#` matches, prefix
  never does), Joint punctuation peek/parse (spaced
  chars reject), upstream ``expected `...` `` messages,
  partial consumption of maximal-munch operators
  (`%%` out of `%%=`), display/to_tokens/line/col,
  standalone peek/parse helpers, trilingual aliases.
- Differential: 30 quote/custom cases vs real syn
  (`--quote-cases` on both dumpers,
  `scripts/quote_compare.sh`, no allowlist) in the CI
  differential job; 187-file corpus and both fuzz seeds
  remain regression gates.
- +60 in-binary cases (1074 -> 1134), demo step11 line
  (run_tests 16 -> 17 checks).
- No new Pirbaba compiler/stdlib problems (SY1/SY2
  workarounds kept; inherited CL36 method-cap worsening
  noted in docs/PIRBABA_PROBLEMS.md, mitigated with lean
  imports + bind_as folding).
- Verdict: CI run 51117888701, commit ff35d5e, all three
  jobs green on Pirbaba 0.13.1 — quote/custom exact
  30/30 divergent 0, corpus 187/187 exact, grammar fuzz
  2500/2500, mutation counts unchanged (454/0/810/1236,
  crash 0), cases 1134/1134, run_tests 17/17, library
  16,787 lines.

## 0.10.0 — Step 10: corpus widening + differential fuzz (2026-12-22)

- Real corpus widened in CI (exact pins, fetched from
  static.crates.io, never vendored): recursive
  `src/**/*.rs` excluding `src/tests/**` of
  serde_derive 1.0.219, heck 0.5.0, itoa 1.0.15,
  ryu 1.0.20, unicode-ident 1.0.18, and memchr 2.7.4,
  alongside the Step 5 syn/quote/proc-macro2 top-level
  scope. Snippets 32-35 added: doc name-value + raw-string
  attrs, async closures,
  const-generics/GAT/precise-capturing/let-chains.
  (`gen { yield ... }` is rejected at expression level,
  like syn 3.0.10 which has no ExprGen; it is not a
  corpus snippet because the fn-body raw fallback would
  mask file-level reject parity.)
- Dump normalization: literal `#[doc = "..."]` /
  `#![doc = "..."]` now dumps as the same `D` line on
  both sides (library lexer deviation unchanged and
  documented).
- Differential fuzz: seeded grammar generator (seed
  2026122201, 2500 files) and token mutation fuzzer over
  the snippets (seed 2026122202, 2500 files), CI-only
  Rust generator + `scripts/fuzz_compare.sh`, 2s
  per-file timeout, first-20 divergent artifacts.
  Methodology and gates in docs/DIFF.md.
- +17 in-binary cases (1057 -> 1074).
- Verdict: CI run 51111121231, commit 222ab66, all three
  jobs green on Pirbaba 0.13.1. Corpus 98 -> 187 files /
  38,532 -> 66,905 lines / 1,241,416 -> 2,290,829 bytes
  (36 snippets + 151 real files: syn 48, quote 7,
  proc-macro2 12, serde_derive 18, heck 9, itoa 2,
  ryu 16, unicode-ident 2, memchr 37), exact 187/187,
  allowlisted 0, divergent 0. Grammar fuzz seed
  2026122201: exact 2500/2500, oracle_reject 0, crash 0.
  Mutation fuzz seed 2026122202: agree-accept exact 454,
  agree-accept divergent 0, agree-reject 810, mismatch
  1236 (permissive 1235 / strict 1, documented
  raw-fallback deviation), crash 0. Cases 1074/1074,
  run_tests 16/16.
- Bugs found by the widened corpus/fuzz and fixed
  in-step: match inner attributes; negative const
  generic args/defaults as folded Lit; doc concat/char/
  int name-value dump; gen-block rejection (struct
  literal named `gen` still parses); earlier-boundary
  rule scoped to statement/arm position; Fn-sugar bound
  return type without-plus; meta path keyword strictness
  (crate/self/super/unsafe/Self stay legal) and
  name-value expr validation; derive-list strictness
  (missing/double comma, keyword segments reject whole
  list); PatPath for `let crate/super/Self`, PatIdent
  for `let self`; trailing-plus bounds retained in
  printing; range-pattern guard endpoint; struct-pattern
  field shorthand accessor; `use ::{self as ..}` flatten;
  `for i in 0.. {}` range end vs body brace. Snippets
  35-36 are the regression corpus for these shapes.
- No new Pirbaba compiler/stdlib problems (SY1/SY2
  workarounds kept).

## 0.9.0 — Step 9: remaining gaps (2026-12-22)

- Frontmatter, upstream-exact: syn 3.0.10's `Frontmatter`
  is an empty `#[non_exhaustive]` placeholder and
  `parse_file` always sets it `None` — a leading `---`
  cargo fence is a parse error upstream. Mirrored:
  `syn_file_has_frontmatter` (always false on parsed
  files) + `syn_file_frontmatter_text`, leading-punct
  items rejected, dump `FILE ... frontmatter=none`,
  corpus snippet 30 (frontmatter error parity). Visit
  coverage stays 187/189 emitted kinds: Frontmatter and
  TypeGroup/ExprGroup cannot arise from source text,
  upstream included.
- Visit hooks: `syn_visit_each` (callback per event,
  `SYN_MUT_STOP` early exit, `SYN_MUT_SKIP` subtree
  pruning) + `syn_visit_prune` (materialized pruned
  stream), ctx helpers `syn_visit_ctx_*`.
- Visit-mut + fold hooks: token callback walk
  `syn_visit_mut_file/expr/pat/type/path/derive_input/meta`
  and `syn_fold_hook_*` (same engine): ctx classified by
  visit kind (ident/lifetime/lit kinds/token-stream
  group/doc), actions keep/skip-group/replace/remove/
  stop/error, `syn_mut_ctx_replace`, reprint+reparse
  validation, edits counted. Plus
  `syn_fold_rename_lifetime_type/expr/file` and
  `syn_fold_rename_ident_meta`. Deviation: one hook
  with kind in ctx instead of 189 per-node methods;
  token-level mutation; macro tokens walked.
- `parse_nested_meta` equivalent: `SynMetaIter`
  (`syn_meta_iter`, `next`/`poroborti`, `remaining`,
  `reset`; early stop by not calling) +
  `syn_meta_parse_nested` callback (stop/error).
- Macro declarative `macro name(params) { body }`:
  Item::Verbatim like upstream `parse_macro2`, with
  name/params/body/params-delim accessors; corpus
  snippet 31. `macro broken;` rejected.
- Differential: FILE frontmatter field + VISITMUT
  total/counts/hash vs real `syn::visit_mut` (oracle
  features visit-mut + fold), corpus 96 -> 98 files.
- +63 in-binary cases (994 -> 1057), demo `step9:` line,
  `run_tests.sh` 15 -> 16 checks. SY2 workaround kept.

## 0.8.0 — Step 8: Meta structured parsing (2026-12-22)

- Structured `SynMeta` / `SynAttribute` (syn
  `src/attr.rs` + `src/meta.rs`): `syn_parse_meta`,
  `syn_parse_attribute` (exactly one `#[...]`/`#![...]`;
  upstream has no `Parse` impl for `Attribute`),
  kind/path/delimiter/style, nested meta list
  (`list_count`/`list_item`, Punctuated<Meta, Comma>
  shape), name-value `value_expr` (full Expr, syn 3) /
  `value_lit`, `require_path_only/list/name_value`
  (upstream messages), `parse_args_expr/type/lit/path`
  + path-list + `syn_meta_parse_args(SYN_PARSE_AS_*)`.
  No closure `parse_nested_meta` — materialized list
  instead (documented deviation).
- `syn_lit_parse_expr/type/path/meta` +
  `syn_lit_parse_as` (LitStr::parse; suffix error after
  parse like upstream; inner spans relative to value).
- Integration: `attr(i)`/`attribute(i)`/`attr_inner(i)`
  on file/item/DeriveInput, member/field/variant/
  variant-field meta, node `attr(i)` on
  type/expr/pat/stmt/block, generic `param_attr`.
  Derive-path extraction unchanged (behaviour
  identical).
- Differential: META subtree under every ATTR (kind,
  delimiter, style, nested META_ITEM tree, META_VALUE
  expr kind) + corpus snippet 29 (meta shapes).
- +62 in-binary cases (932 -> 994), demo `meta:` line,
  `run_tests.sh` 14 -> 15 checks. SY2 workaround kept
  (fix not in 0.13.1); SY1 split workaround kept
  (safe-but-deferred, see 0.7.1).
- Verdict (CI run 51083668424, commit fa8a299, all
  three jobs green, Pirbaba 0.13.1): in-binary cases
  PASS 994/994 (932 + 62), `run_tests.sh` 15/15,
  differential exact 96 / allowlisted 0 / divergent 0
  (corpus 96 files / 38,508 lines / 1,241,187 bytes,
  META subtree included), SY1 probe builds-and-runs
  exit 0. Library 14,549 lines. Fix rounds were ours:
  moved-handle returns, doc attr-form detection
  (`#[doc(hidden)]` is Meta::List, not a doc comment —
  14 divergent files, all that class), one test
  expectation (doc body has no leading space).
  `#[doc = "..."]` literal form is unit-tested but not
  in the corpus snippet: proc-macro2 tokenizes it as a
  doc token, our lexer does not (token-layer
  deviation, documented).

## 0.7.1 — Pirbaba 0.13.1 re-pin slice (2026-12-22)

- CI floor/pin moved Pirbaba 0.13.0 -> **0.13.1**
  (package requires Pirbaba >= 0.13.1; floor check now
  parses the patch version). 0.13.1 ships the SY1
  else-if-chain-depth fix (pirbaba-lang main `24eac849`:
  snapshot varcount array overwrote the assembler table
  pointer at depth 48). No library code change.
- SY1 probe rebuilt as the **original unsplit shape**:
  `tools/sy1-probe/main.prr` is now one function with a
  40-branch `nahole jodi` chain over every Expr kind
  (683 lines, dump_expr_a..d branch order, real accessor
  work + recursion) — the shape that segfaulted
  0.12.0/0.13.0. The earlier synthetic probe used
  sequential `jodi` statements and never triggered the
  bug. Probe is still not a required gate; it reports
  `SY1_PROBE_RESULT` explicitly.
- Shipped split workaround in `tools/dump/dump_expr.prr`
  **kept** (safe-but-deferred): consolidating it back is
  a refactor with regression risk and no user-visible
  benefit; the probe proves the unsplit shape is now
  safe on 0.13.1. SY2 workaround (define-callee-first)
  also kept — its fix is in flight on pirbaba-lang main,
  not in 0.13.1.
- Verdict (CI run 51079536077, commit adc2671, all
  three jobs green, Pirbaba 0.13.1): in-binary cases
  PASS 932/932, `run_tests.sh` 14/14, differential
  exact 95 / allowlisted 0 / divergent 0 (corpus 95
  files / 38,440 lines / 1,239,955 bytes) — identical
  to the 0.13.0 baseline. SY1 original-shape probe:
  `SY1_PROBE_RESULT=builds-and-runs pirbaba=0.13.1
  exit=0`, prints `sy1-probe ok`. First re-pin run
  51079141242 was green on all gates but the probe
  reported `diagnostic exit=1` (our bug: `notun()` is a
  dump_core helper, not std); fixed in adc2671.

## 0.7.0 — Step 7 (2026-12-22)

- Visit traversal (`SynVisit`, syn `src/visit.rs`):
  `syn_visit_file/item/expr/pat/type/path/generics/bound/
  stmt/block/use_tree/derive_input/lit` walk a parsed
  handle and return the traversal as a flat event stream
  in upstream pre-order (wrapper event, variant event,
  then children in struct-field order: `Expr`,
  `ExprBinary`, left subtree, `BinOp`, right subtree).
  Deviation vs upstream: syn's `Visit` is a trait with
  one overridable method per node type (189 in syn
  3.0.10); Pirbaba has no trait-object callback shape
  that fits this handle API, so the traversal is
  materialized instead — `count()`, `kind(i)` /
  `depth(i)` / `line(i)` / `col(i)`, `name(i, out)` /
  `text(i, out)`, `count_kind(kind)`, `is_empty()`, with
  `SYN_VISIT_<UPPER_SNAKE>` kind constants in upstream
  alphabetical order and `syn_visit_kind_name(kind, out)`.
  Macro token streams are not parsed, like upstream:
  no `Expr` events inside a macro body. There is no
  visit-mut; mutation is the fold subset below.
- Fold subset (`src/fold.rs` shape, token-level
  deviation): `syn_fold_rename_ident_file/expr/pat/type/
  path/derive_input(handle, old, new, out, err)` and
  `syn_fold_replace_lit_expr(expr, old_repr, new_repr,
  out, err)` return the replacement count, or -1 with
  `err` set (e.g. an invalid new identifier). Upstream
  `Fold` rebuilds the tree node by node through
  overridable methods; here the fold is a token-level
  rewrite over the handle's canonical printed form,
  re-printed to `out` — whole-identifier / whole-literal
  matches only (no substring renames), no per-node
  hooks, and no other fold entry points yet.
- Differential harness: new `VISIT` / `VISITCOUNT` /
  `VISITHASH` dump section comparing the visit event
  stream (per-kind counts plus a hash over the emitted
  kind sequence; see [docs/DIFF.md](docs/DIFF.md)) and
  corpus snippet 28 (visit/fold shapes), corpus
  94 -> 95 files. Measured (CI run 51056675219, commit
  f21327b, all three jobs green, Pirbaba 0.13.0): corpus
  95 files / 38,440 lines / 1,239,955 bytes, **exact 95,
  allowlisted 0, divergent 0** (VISIT section included).
  Progression: compile red 51050479602 (`sy_parse_attrs`
  arity) -> compile red 51051680904 (`SynVisit` method
  order; SY2 candidate, see
  [docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md))
  -> differential exact 63 / divergent 32 (51052033694)
  -> 94 / 1 (51055123940) -> 95 / 0 (51056675219).
- +86 in-binary cases (846 -> 932: visit expr
  order/depth/span 18, file/item/derive/use-tree 20,
  type/path/generics/bound/pat/stmt/block/lit/deep/
  macro 26, fold rename 12, fold pat/derive/lit/
  no-match/error 10; PASS 932/932) and two demo lines
  (`visit: events=<n> exprs=<n> idents=<n>`,
  `fold: total + total`), `run_tests.sh` 12 -> 14
  checks (14/14). Library 13,736 lines (`src/lib.prr`).
  SY1 probe builds-and-runs, exit 0.
- SY1 update: fixed on pirbaba-lang main `24eac849`
  (else-if chain depth: a snapshot varcount array
  overwrote the assembler table pointer at depth 48);
  released Pirbaba 0.13.0 still contains the bug, so
  the <90-line / shallow else-if workaround stays in
  shipped code until this repo re-pins to the fix
  release. No registry publish/signing in this step.

## 0.6.0 — Step 6 (2026-12-22)

- DeriveInput layer (`SynDeriveInput`, syn `src/derive.rs`
  + `src/data.rs`): `syn_parse_derive_input` with
  Banglish/Bangla aliases (struct/enum/union only,
  upstream data rules: union named-fields only,
  tuple-struct where-clause after the parens, unnamed
  field defaults rejected with upstream's message, named
  field defaults kept as `Expr` nodes, trailing tokens an
  error) plus `SynItem::derive_input()` conversion.
  `Data`/`Fields` kinds, `semi_token`, field/variant
  accessors (attrs, vis + restricted-vis text, type
  node/text, defaults, discriminants), derive-path
  extraction (`#[derive(Debug, serde::Serialize)]` ->
  `Debug`, `serde::Serialize`), canonical printing, and
  `split_for_impl` text parts: `impl_generics`
  (lifetimes first, bounds + parameter attrs kept,
  defaults stripped, trailing-comma punct reuse),
  `ty_generics`/`type_generics`, `turbofish`,
  `where_clause` (empty params/where print nothing).
  `syn_data_kind_name` / `syn_fields_kind_name`.
- Field/variant/member attribute records and
  restricted-vis text are now retained library-wide
  (member records 16 -> 24 words; tuple-variant
  `variant_field_count` now counts tuple fields);
  generic-parameter attrs are retained and printed.
  New `SynItem` accessors: `member_vis_text`,
  `member_attr_count/path/tokens/meta`,
  `variant_fields_kind`, `variant_field_vis/vis_text`.
- Differential harness: `DERIVE` subtree inside every
  struct/enum/union item tree (attrs, derive paths,
  split parts as token lines, fields/variants with attrs
  and defaults/discriminants) on both dumpers, plus
  corpus snippets 25/26/27 (derive structs/unions,
  enums, generics). Field/variant attrs are compared
  there even though the MEMBER section still omits them;
  enum MEMBER variant vis is hardcoded `inherited`
  (upstream discards variant vis) and named variant
  fields dump their real vis. Allowlist stays empty.
  Measured (CI run 51040911016, commit 5175a6a, both
  jobs green, Pirbaba 0.12.0 pinned): corpus 94 files /
  38,153 lines / 1,232,687 bytes (27 snippets + 67 real
  files); exact 94, allowlisted 0, divergent 0.
  Progression: first compare exact 91 / divergent 3
  (run 51040543343; that run got Pirbaba 0.13.0,
  published mid-step, before CI was pinned to 0.12.0 to
  finish Step 6 as briefed) -> fix batch 94/0. Fix-batch
  bugs were ours: where-clause trailing comma dropped
  from split tokens, precise capturing used in a where
  bound in a corpus snippet (upstream rejects it there),
  and a test expecting `where T: Clone(T);` to reject
  (upstream parses it as a parenthesized bound).
- +89 in-binary cases (757 -> 846: derive
  struct/union/attrs/fields 35, enum/variants 20,
  generics/split/errors 34; PASS 846/846 in the green
  run above) and one demo line (`derive: Struct Pair
  derives=2 Debug,Clone impl=<'a, T: Clone>
  ty=<'a, T>`), `run_tests.sh` 11 -> 12 checks (12/12).
  Library 10,828 lines; dump main.prr 916 lines; oracle
  2,047 lines of Rust.
- Stayed on released Pirbaba 0.12.0 for the Step 6
  proof (CI pinned after 0.13.0 published mid-step).
  Then, as a separate labelled slice in the same step
  report: CI re-pinned to Pirbaba 0.13.0 (floor 0.13,
  package now requires >= 0.13) plus an `sy1-probe` CI
  job (not a gate) building a synthetic ~530-line
  branch-heavy consumer function to isolate SY1 against
  0.13.0. Verdict (CI run 51041835777, commit eb3a3e6,
  all three jobs green, Pirbaba 0.13.0): cases PASS
  846/846, `run_tests.sh` 12/12, differential exact 94 /
  allowlisted 0 / divergent 0 (counts unchanged), and
  `SY1_PROBE_RESULT=builds-and-runs pirbaba=0.13.0
  exit=0` (synthetic shape class; not claimed as proof
  SY1 is fixed upstream).
  The <90-line workaround stays in shipped code
  regardless until the creator chat rules. No registry
  publish/signing in this step.

## 0.5.0 — Step 5 (2026-12-22)

- Differential harness vs real syn 3.0.10: `tools/oracle/`
  (`syn-oracle`, Rust, syn pinned exactly + `Cargo.lock`,
  built `--locked` in CI only) and `tools/dump/`
  (`syn-dump`, Pirbaba) both emit canonical dump spec v1;
  `scripts/diff_compare.sh` requires byte-identical dumps
  over `tools/corpus/snippets/` (24 hand-written files) and,
  in CI, the real top-level `src/*.rs` of the published
  syn 3.0.10 / quote 1.0.47 / proc-macro2 1.0.107 crates
  (fetched at run time, never committed). Spec,
  normalizations and allowlist policy: `docs/DIFF.md`;
  CI `differential` job. Where this library has no accessor
  yet (predicate bound text, GAT generics, member
  flags/attrs/structured inputs, expr/pat qself position,
  method turbofish args, ...), the spec encodes the lossy
  form both sides can emit and the gap is listed in
  `docs/PARITY.md` — nothing is silently faked.
  Measured (CI run 51036679086, commit 74844ab, both jobs
  green): corpus 91 files / 37,952 lines / 1,229,229 bytes
  (24 snippet files + top-level `src/*.rs` of syn 3.0.10 /
  quote 1.0.47 / proc-macro2 1.0.107 fetched in CI);
  exact 91, allowlisted 0, divergent 0. Exact-match on
  this corpus only, under the canonical dump
  normalizations in `docs/DIFF.md`; allowlist empty.
  Progression: first full compare exact 24 / divergent 67
  (run 51033137049) -> fix batch 1 exact 67 / divergent 24
  (51034606427) -> fix batch 2 exact 91 / divergent 0.
- Genuine pirbaba-syn bugs found by the harness and fixed
  in the two batches: FLAT indent (dump tool), statement
  macro paren/bracket shape, empty-statement verbatim
  text, let-else `EXPR Block` wrapper (dump tool), qself
  leading colon, trait-alias dead branch, float trailing
  dot (`2.` plus body cascade), member mut/ref/subpattern
  printer, item macro invocation shape (dump tool),
  doc-token range text newline (`syntax_tree!` truncation,
  16 files), keyword+`!` macro misparse (21 files),
  block-expression statement-boundary continuation, and
  trailer call/index on block expressions (tt.rs match
  body + fallback for-loop). +61 regression cases
  (696 -> 757; batch 1 +31, batch 2 +30).
- `SynItem::inner_count()` / `inner_item(i)`: inline body
  sub-items (mod inner items; impl/trait/foreign share the
  parse) as full `SynItem` trees, instead of only the lossy
  member conversion. Found by the harness (mod trees could
  not be dumped recursively); +3 in-binary cases
  (693 -> 696).
- Regression at Step 5 close: `run_tests.sh` 11/11,
  in-binary cases PASS 757/757 (696 at Step 5 start + 31
  batch 1 + 30 batch 2). Library 9,643 lines
  (`src/lib.prr`); dump tools 402 + 1,194 + 710 lines;
  oracle 1,901 lines of Rust.
- Pirbaba problem SY1 (compiler segfault on the large
  `dump_expr` function, Pirbaba 0.12.0): bisected and
  worked around by splitting `dump_expr`/`dump_pat` into
  sub-functions, with the raw code/env callback for the
  stmt->item cycle (`kaj` parameters are move-only and
  `&kaj` types are rejected). Workaround verified by the
  green CI run above; SY1 itself stays open for the
  Pirbaba creator — see `docs/PIRBABA_PROBLEMS.md`.

## 0.4.0 — Step 4 (2026-12-22)

- Literal value layer (`SynLit`, syn `src/lit.rs`):
  `value_string` / `value_bytes` / `value_char` /
  `value_byte` / `value_bool` with full unescaping
  (simple escapes, `\xNN` ASCII range rule for str/char,
  `\u{...}` 1-6 digits with underscore and scalar rules,
  line continuation, raw strings with hash counts),
  byte-string non-ASCII rejection, C-string NUL rules
  (`\0`/`\x00`/`\u{0}`/raw NUL all rejected), `suffix`,
  `base10_digits` at arbitrary precision (radix prefixes,
  underscores, float exponent normalization),
  `parse_i64` / `parse_u64` / `parse_f64` with overflow
  errors, and `syn_lit_*_new` constructors with
  re-quoting. Invalid literals return
  `SYN_ERR_INVALID_LITERAL` positioned into the repr
  (upstream unwraps/panics; documented deviation).
  Reachable via `syn_parse_lit`, `SynExpr::lit()`,
  `SynPat::lit()`, `TokenStream::token_lit()`.
- Structured `UseTree` (all 5 syn variants: Path / Name /
  Rename incl. `as _` / Glob / Group with nesting,
  trailing comma, empty group), leading `::`,
  `self`/`crate`/`super` roots, canonical printing, and
  a flatten helper (full paths + renames). Integrated
  into use items (`use_tree()`, `use_leading_colon()`,
  canonical `detail` text, group idents now counted in
  `count1`); raw capture fallback retained. Standalone
  `syn_parse_use_tree` with Banglish + Bangla aliases.

## 0.3.0 — Step 3 (2026-12-22)

- Structured Expr / Stmt / Pat layer: 38 of syn's 40 `Expr`
  variants structured (Group/Verbatim cannot arise from
  source text in this lexer, like Type::Group), 17 of 18
  `Pat` variants (Verbatim partial), all 4 `Stmt` variants
  plus `Block`, match `Arm`, struct `FieldValue`/`FieldPat`.
  Precedence-climbing parser following syn's precedence
  table (assign/range/or/and/compare/bit/shift/sum/product/
  cast), comparison-chaining error, range-not-LHS rule,
  struct literals forbidden in scrutinee position,
  let-chain RHS at Compare precedence, closure vs `|`
  disambiguation, tuple-index float-literal splitting
  (`t.0.1`). Canonical printing for all of it.
- Integrated into items: fn bodies (incl. member fns) are
  structured `Block` (`body_block()` / `member_body_block()`),
  const/static initializers, enum discriminants and assoc
  const defaults are `Expr` nodes (`expr_node()` /
  `member_expr_node()`), array lengths are `Expr` nodes
  (`SynType::len_expr()`), const generic arguments keep
  their `Expr`, fn argument patterns are `Pat` nodes
  (`input_pat()`). Raw-text fallback retained so no earlier
  item is lost.
- Standalone `syn_parse_expr` / `syn_parse_pat` /
  `syn_parse_stmt` / `syn_parse_block` with Banglish +
  Bangla aliases, `syn_expr_kind_name` / `syn_pat_kind_name`.
  Cast types no longer swallow a following binary `+`
  (`x as i32 + 1`).

## 0.2.0 — Step 2 (2026-12-22)

- Structured Type / Path / Generics layer: every syn `Type`
  variant source syntax can produce, `Path` with angle /
  turbofish / parenthesized Fn-sugar arguments and all
  `GenericArgument` forms, qualified paths with qself,
  generic params (lifetime/type/const, bounds, defaults),
  bounds (`?Sized`, `for<>`, precise capturing `use<...>`,
  verbatim `[const]`/`const`/`~const`/`async` mirroring
  upstream syn 3.0.10), where type/lifetime predicates.
  Canonical printing for all of it.
- Integrated into items: fn inputs/receiver/return,
  struct/enum/union field types, variant payloads, impl
  trait/self/where, trait supertraits + assoc-type
  bounds/defaults, type-alias targets, const/static types.
  Raw-text fallback retained so no Step 1 item is lost;
  generics/where/bounds text fields are now canonical.
- Standalone `syn_parse_type` / `syn_parse_path` /
  `syn_parse_generics` / `syn_parse_bound` with Banglish +
  Bangla aliases. Field/member comma splitting is now
  angle-depth aware (`HashMap<K, V>` fields).

## 0.1.0 — Step 1 (2026-12-22)

- Rust lexer in Pirbaba (the proc-macro2 layer syn stands
  on): idents incl. raw, lifetimes, literals with suffixes
  (str/byte-str/c-str/raw/char/byte/int/float), multi-char
  punct operators, nested groups, comments/doc comments,
  per-token spans, positioned errors, TokenStream printing.
- First AST layer: `syn_parse_file` (BOM, shebang, inner
  attributes) and the item subset use / fn / struct / enum /
  impl / trait / const / static / type / mod / union /
  macro / extern crate / foreign mod / trait alias /
  verbatim, with attributes, visibility, generics/where raw
  text, fields/variants/members.
- Trilingual entry points (English/Banglish/Bangla).
- Upstream reference: dtolnay/syn 3.0.10 @7774c5a.
  Requires Pirbaba >= 0.12. MIT OR Apache-2.0.
