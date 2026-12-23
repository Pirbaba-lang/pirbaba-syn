# 1.0 readiness audit — pirbaba-syn (Step 17, 2026-12-23)

## Verdict: NOT_READY for 1.0

Omissions first. The library is a measured, differentially
exact copy of syn 3.0.10's *source-text* surface on the
corpus and fuzz seeds below, but 1.0 means a frozen public
API consumers can depend on, distributed the way Pirbaba
consumers actually fetch packages. Three things block that
today, none of them parser coverage:

1. **Not published.** No registry package, no signing.
   A consumer today needs a git checkout / path dependency.
   (Owner: user gate — publish + signing seed.)
2. **API not frozen, and 1:1:1 alias coverage is partial.**
   English entry points are complete; Banglish aliases cover
   the main entries, Bangla fewer. Freezing now would freeze
   that asymmetry into 1.0. (Owner: pirbaba-syn + user
   approval of the freeze list below.)
3. **Compiler-owned limits sit inside the consumer path.**
   CL36 (~512 impl-method cap incl. std; this library alone
   is 475 methods, headroom 37 before std imports), SY2
   define-callee-first workaround in shipped code, SY1 split
   workaround kept deferred, and prebuilt `.prlib`
   distribution unproven for a library this size (CL51-class
   size limit reported by pirbaba-clap; not measured here).
   A 1.0 consumer importing extra std modules can hit CL36
   through no fault of their code. (Owner: Pirbaba compiler.)

Everything else below is either DONE with CI evidence or a
documented PARTIAL deviation that a 1.0 could honestly ship
*if* the user accepts it in the freeze list.

## Evidence base (CI, Pirbaba 0.13.1; Step 14 verdict recorded after CI)

- In-binary cases **1239/1239** (1182 + 57 Step 14),
  run_tests **18/18** (CI run 51145769244, commit
  987dd08, all 4 jobs green on Pirbaba 0.13.1).
- Step 14 differential **463/463 exact** (30 print/
  roundtrip, 12 attr, 8 eq/hash/clone, 48 float reprs,
  200+100 float-fuzz digits, 34 XID) and corpus-wide
  print-file **187/187 exact**, allowlisted 0.
- Differential corpus **187 files / 66,905 lines exact
  187/187, allowlisted 0** vs real syn 3.0.10 (oracle,
  exact pins; docs/DIFF.md normalizations).
- Grammar fuzz seed 2026122201 **2500/2500 exact**, crash 0.
- Mutation fuzz seed 2026122202: agree-accept exact 454,
  agree-reject 810, **mismatch 1236 counted** (permissive
  raw-fallback; strict accept/reject parity NOT claimed).
- Quote/custom differential **30/30**, hook differential
  **16/16**, both allowlist-free.
- Fresh-install consumer proof: `consumer-proof` CI job
  (clean HOME, released Pirbaba 0.13.1 installer, consumer
  program using derive+meta+quote+hooks against a copied
  package dir, exact output asserted). Added Step 13.
- Library one file `src/lib.prr`, 19,908 lines /
  850,674 bytes at Step 14; upstream
  syn ~51,809 LOC + proc-macro2 lexer underneath.

Exactness is scoped to that corpus/fuzz/templates. It is
not a universal parity claim.

## Surface matrix vs syn 3.0.10

| Area | Status | Gap / evidence |
|---|---|---|
| Lexer / TokenStream (proc-macro2 layer) | PARTIAL | Handles + indexed access; LIFETIME/DOC first-class tokens (deviation), multi-char punct single token, XID validation Unicode 16.0 DONE Step 15 (684/800 ranges, 3254 boundary codepoints exact vs unicode-ident 1.0.18), invalid UTF-8 rejected, no iterator protocol, `Delimiter::None` absent |
| Span | PARTIAL | Per-token line/col/byte; no call_site/join/hygiene; attr-inner spans approximate |
| Error | PARTIAL | SynError kind/message/line/col/byte; no combine, no to_compile_error |
| File / items (16 kinds) | PARTIAL | All item kinds parse + canonical item/file print DONE Step 14 (`syn_item_print`/`syn_file_print`, roundtrip reparse-stable, differential vs quote::ToTokens token-normalized incl. corpus print-file); macro rules structure missing; fn-body token-text fallback prints `{}`; frontmatter upstream-exact (never populated in 3.0.10) |
| Type / Path / Generics / bounds / where | PARTIAL | 14/15 Type variants (Group unreachable from source); all GenericArgument forms; type/predicate attrs retained as records + structured meta (Step 14 accessors/print) |
| Expr / Pat / Stmt / Block | PARTIAL | Expr 38/40, Pat 17/18 (Group/Verbatim unreachable); expr/pat/stmt/arm/field/input attrs retained + structured meta + print (Step 14); macro tokens token-spaced |
| Lit values | PARTIAL | Full unescaping + validation; parse_f64/f32 correctly rounded DONE Step 14 (exact rational, bit-exact vs Rust parse on measured + fuzz-digit sets); invalid literal = positioned error, not upstream panic |
| UseTree | DONE | 5 variants + flatten helper (extension) |
| DeriveInput / split_for_impl | DONE | Struct/enum/union, upstream reject message, derive extraction |
| Meta / Attribute / parse_args / LitStr::parse / parse_nested_meta | DONE | Nested lists, name-value expr, require_* upstream messages; no user Parse impls |
| visit / visit_mut / fold | PARTIAL | Registry registrable 189/189, 190/190, 191/191; emitted 187 kinds; registry vs trait methods, source-range surgery, Vec never fires, macro tokens walked |
| parse_quote | PARTIAL | Template + repetition + typed bindings; token-text bindings, positioned error not panic, nested repetition rejected |
| custom_keyword / custom_punctuation | DONE | Exact-ident + Joint adjacency, upstream messages |
| Printing (quote/ToTokens) | PARTIAL | Canonical print for type/path/generics/expr/pat/stmt/block/derive/meta + item/file DONE Step 14; no ToTokens for arbitrary nodes |
| Parse trait / Parser / lookahead | PARTIAL | Fixed entry points + SynParseInput cursor; no user Parse impls, no peek/lookahead combinator API |
| Feature flags (derive/full/parsing/printing/visit/visit-mut/fold/clone-impls/extra-traits/proc-macro) | MISSING | One configuration, everything on; no proc-macro bridge (no Pirbaba proc-macro host exists to bridge to) |
| Clone / Debug / Eq / Hash (extra-traits) | PARTIAL | DONE Step 14 as free functions per handle: deep clone (print+reparse, spans reset — upstream preserves spans), structural eq (span-insensitive + eq_spans), FNV-1a hash over Debug dump (eq implies equal hash; values differ from upstream), Debug-style structured dump (not byte-identical to derived Debug) |
| Serde impls | N/A | Upstream syn 3.0.10 has no serde feature/impls (checked Cargo.toml + lib.rs) |
| syn-3 extras (Safety, gen fn, contracts) | PARTIAL | Frontmatter exact; gen fn verbatim fallback |
| Accept/reject strictness | PARTIAL | Mutation mismatch 0/2500 on ten measured seeds Step 17 (four legacy + six hard17, 25,000 files; grammar exact 25,000/25,000; crash/divergent 0; hard17 mismatch gated at zero), parity claimed seed-scoped only |
| Distribution | MISSING | No registry publish/signing; prebuilt .prlib unproven at this size; path/git dependency only |
| Docs | DONE | Per-function API reference DONE Step 14: docs/API.md lists 1348/1348 public entry points (326 free + 37 Bangla + 475 methods + 486 constants + 24 handles) |

## API inventory (measured, src/lib.prr)

- Handle types: **24** (`TokenStream`, `SynFile`, `SynItem`,
  `SynError`, `SynType`, `SynPath`, `SynGenerics`,
  `SynBound`, `SynExpr`, `SynPat`, `SynStmt`, `SynBlock`,
  `SynLit`, `SynUseTree`, `SynDeriveInput`, `SynMeta`,
  `SynAttribute`, `SynQuote`, `SynCustomKeyword`,
  `SynCustomPunctuation`, `SynParseInput`, `SynVisit`,
  `SynMetaIter`, `SynHooks`). Type names English only
  (no type alias in Pirbaba, CL1).
- Free functions `syn_*`: **326** (226 at Step 13; Step 14
  added 100 free functions, impl methods unchanged), of
  which Banglish aliases cover the main entries.
- Bangla functions: **37**. Bangla methods: **0**.
- Impl methods: **475** (CL36 cap ~512 incl. std),
  of which Banglish method aliases ~32 (`doirgho`, `nam`,
  `dhoron`, `lekha_koro`, ...); the rest English.
- Constants: **486** `sthir`, 9 Banglish + 9 Bangla
  (token kinds only); the rest `SYN_*` English.

So 1:1:1 holds for the main entry points (parse_*,
tokenize, quote/custom constructors, hook constructors)
and token-kind constants, and does **not** hold for the
full surface: 326 free functions vs 37 Bangla, 475
mostly-English methods, 486 mostly-English constants. Closing that fully would add
hundreds of alias methods and blow CL36 — alias completion
is compiler-blocked, not just unfinished work.

## API freeze list (proposed, user approval owed)

Freeze as 1.0-stable if the user accepts the PARTIALs:

- All `syn_parse_*` entry points + error contract
  (`&bodlano SynError`, kind 0 = ok).
- Handle accessor shapes (indexed access, nijlekha
  out-params, nothing freed / epoch = process).
- Constant values (`SYN_*` kind ids are wire-visible in
  dumps and hook registration; renumbering = breaking).
- Hook registry semantics (KEEP/SKIP/STOP/REPLACE/REMOVE/
  ERROR, method-name registration).
- Quote template syntax (`#name`, `#(#items),*`).

Breaking-change risks to decide before freeze:

- Duplicate surfaces: fold rename/replace subset (Step 7)
  vs hook registry (Step 12); visit event stream vs hooks;
  `syn_visit_mut_*` token walk vs registry visit-mut.
  Keeping all is compatible; removing any is breaking.
- `syn_parse_generics` accepts trailing where (upstream
  parse_quote generics rejects); tightening = breaking.
- Permissive fallback: tightening accept/reject toward
  upstream strictness changes behaviour for inputs that
  parse today.
- Doc-token and lifetime token kinds are deviations a
  future proc-macro2-faithful lexer would break.

## Blockers by owner

**User decision**
- Registry publish + signing (seed is his) — or accept
  git/path-only distribution for 1.0.
- Approve API freeze list + accepted PARTIALs above.
- 1:1:1 ruling: freeze with partial alias coverage, or
  wait for compiler headroom.

**Pirbaba compiler**
- CL36 method cap: 475/512 before consumer std imports.
- SY2 fix release + re-pin, then drop define-callee-first.
- SY1 split workaround consolidation (safe since 0.13.1,
  deferred; not a blocker, listed for honesty).
- Prebuilt .prlib size limit (CL51 class) — measure or
  rule source-only distribution.

**pirbaba-syn fixable — Step 14 (2026-12-23)**
- Item-level canonical printer: **DONE** (all 16 item
  kinds + file, roundtrip, quote differential +
  corpus print-file; PARTIAL remainders: fn-body
  fallback prints `{}`, macro_rules semi token not
  retained).
- Attr records on expr/pat/type/stmt/arm/field/input:
  **DONE** (retained records + structured meta +
  accessors + print; differential ATTR cases exact).
- Deep clone/eq/hash + Debug: **DONE/PARTIAL** (clone
  spans reset; hash/Debug formats differ from upstream
  derived impls, relations differential-checked).
- parse_f64 correct rounding: **DONE** (+ f32 bits;
  bit-exact measured + fuzz digits).
- XID ident validation: **DONE/PARTIAL** (Unicode 15.0
  tables; upstream 16.0 delta remains). Strictness
  tightening still breaking, needs freeze ruling first.
- Per-function API reference: **DONE** (1348/1348).

## Step 13 fixes made during audit

- Stale headers corrected: docs/PARITY.md intro (said
  Step 10 / 0.10.0), docs/API.md title (Step 11 / 0.11.0),
  src/lib.prr header (Step 7).
- README quickstart imported 9 std modules against its own
  lean-import warning (CL36 risk for copy-paste consumers);
  trimmed to alloc/io/string/syn, matching the consumer
  proof program.
- NOTICE file added (attribution: independent
  reimplementation, upstream syn by dtolnay, MIT OR
  Apache-2.0; license files were present and correct).
- Consumer proof example + script + CI job added.
- Package bumped 0.12.1 (docs/CI/example only; library
  behaviour unchanged, header comment aside).

## Recommendation

Do not tag 1.0 yet — verdict remains **NOT_READY** after
Step 14. Every pirbaba-syn-fixable blocker from the
Step 13 audit is closed or labelled PARTIAL with its
remainder above; what remains is user-owned (publish +
signing, freeze + PARTIAL acceptance, 1:1:1 ruling) and
compiler-owned (CL36, SY2 re-pin, prebuilt size). Step 15
options: (a) freeze+publish gate on user rulings,
(b) SY2 re-pin when its release lands, (c) strictness
tightening after the freeze ruling, (d) Unicode 16.0
XID tables.

## Step 15 update (2026-12-23)

Unicode 16.0 XID and strictness tightening (the Step 15
options (c)+(d) above) are DONE: XID boundary
differential 3254 codepoints exact, step15 cases
3319/3319, mutation mismatch 1236 -> 22 on seed
2026122202 (permissive 22, strict 0) and 35 on fresh
seed 2026122302 (32/3), corpus/print/grammar/quote/
hooks/step14 all held, cases 1283/1283, library
20,364 lines / 869,425 bytes (CL52 headroom ~130 KB),
impl methods 475 (CL36 unchanged). CI run 51222543461
differential green; final all-jobs verdict on the docs
commit. Verdict remains **NOT_READY** for 1.0: remaining
blockers are user-owned (publish/signing, freeze +
PARTIAL acceptance, 1:1:1 ruling) and compiler-owned
(CL36 headroom 37, SY2 re-pin, prebuilt size, CL52).
Step 16 options: (a) freeze+publish on user rulings,
(b) SY2 re-pin when its release lands, (c) strictness
remainder classes, (d) Unicode 17/18 XID only with a
deliberate oracle unpin from unicode-ident 1.0.18.

## Step 16 update (2026-12-23)

Strictness remainder (the Step 16 option (c) above) is
DONE as measured: mutation mismatch **0/2500 on all
four seeds** (2026122202 22 -> 0, 2026122302 35 -> 0,
fresh 2026122402 27 -> 0, fresh 2026122502 3 -> 0;
agree-accept divergent 0, crash 0), grammar exact
2500/2500 on four seeds, corpus/print 187/187, step16
66/66, step15 3319/3319, step14 463/463, quote 30/30,
hooks 16/16, cases 1283/1283, library 20,602 lines /
879,815 bytes (CL52 headroom ~120 KB), impl methods
475 (CL36 unchanged). CI run 51235171022 all 4 jobs
green on Pirbaba 0.13.1; final verdict on the docs
commit. Accept/reject parity is seed-scoped, not
universal, so the strictness row stays PARTIAL.
Verdict remains **NOT_READY** for 1.0: remaining
blockers are user-owned (publish/signing, freeze +
PARTIAL acceptance, 1:1:1 ruling) and compiler-owned
(CL36 headroom 37, SY2 re-pin, prebuilt size, CL52).
Step 17 options: (a) freeze+publish on user rulings,
(b) SY2 re-pin when its release lands, (c) 1:1:1 /
CL36 headroom work, (d) more fresh mutation seeds /
grammar templates to widen the strictness evidence.

## Step 17 update (2026-12-23)

Harder fuzz evidence (the Step 17 option (d) above) is
DONE as measured: grammar exact **2500/2500 on all ten
seeds** and mutation mismatch **0/2500 on all ten
seeds** (four legacy + six hard17 rounds, 25,000 +
25,000 files; agree-accept exact 3,497, agree-reject
21,503, divergent 0, crash 0; hard17 mismatch gated at
zero), corpus/print 187/187, step16 66/66, step15
3319/3319, step14 463/463, quote 30/30, hooks 16/16,
cases 1328/1328, library 20,833 lines / 892,053 bytes
(CL52 headroom ~108 KB), impl methods 475 (CL36
unchanged). CI run 51270231641 all 4 jobs green on
Pirbaba 0.13.1; final verdict on the docs commit.
Accept/reject parity is seed-scoped, not universal, so
the strictness row stays PARTIAL. Verdict remains
**NOT_READY** for 1.0: remaining blockers are
user-owned (publish/signing, freeze + PARTIAL
acceptance, 1:1:1 ruling) and compiler-owned (CL36
headroom 37, SY2 re-pin, prebuilt size, CL52).
Step 18 options: (a) freeze+publish on user rulings,
(b) SY2 re-pin when its release lands, (c) 1:1:1 /
CL36 headroom work.
