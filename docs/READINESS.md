# 1.0 readiness audit — pirbaba-syn (Step 13, 2026-12-23)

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

## Evidence base (CI, Pirbaba 0.13.1, package 0.12.0)

- In-binary cases **1182/1182**, run_tests **18/18**
  (run 51123872671).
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
- Library 17,935 lines, one file `src/lib.prr`; upstream
  syn ~51,809 LOC + proc-macro2 lexer underneath.

Exactness is scoped to that corpus/fuzz/templates. It is
not a universal parity claim.

## Surface matrix vs syn 3.0.10

| Area | Status | Gap / evidence |
|---|---|---|
| Lexer / TokenStream (proc-macro2 layer) | PARTIAL | Handles + indexed access; LIFETIME/DOC first-class tokens (deviation), multi-char punct single token, no XID validation, no iterator protocol, `Delimiter::None` absent |
| Span | PARTIAL | Per-token line/col/byte; no call_site/join/hygiene; attr-inner spans approximate |
| Error | PARTIAL | SynError kind/message/line/col/byte; no combine, no to_compile_error |
| File / items (16 kinds) | PARTIAL | All item kinds parse; item-level canonical printing missing (token-spaced text); macro rules structure missing; frontmatter upstream-exact (never populated in 3.0.10) |
| Type / Path / Generics / bounds / where | PARTIAL | 14/15 Type variants (Group unreachable from source); all GenericArgument forms; type/predicate attrs counted not kept |
| Expr / Pat / Stmt / Block | PARTIAL | Expr 38/40, Pat 17/18 (Group/Verbatim unreachable); expr/pat/arm attrs counted not kept; macro tokens token-spaced |
| Lit values | PARTIAL | Full unescaping + validation; parse_f64 not correctly rounded for long digits; invalid literal = positioned error, not upstream panic |
| UseTree | DONE | 5 variants + flatten helper (extension) |
| DeriveInput / split_for_impl | DONE | Struct/enum/union, upstream reject message, derive extraction |
| Meta / Attribute / parse_args / LitStr::parse / parse_nested_meta | DONE | Nested lists, name-value expr, require_* upstream messages; no user Parse impls |
| visit / visit_mut / fold | PARTIAL | Registry registrable 189/189, 190/190, 191/191; emitted 187 kinds; registry vs trait methods, source-range surgery, Vec never fires, macro tokens walked |
| parse_quote | PARTIAL | Template + repetition + typed bindings; token-text bindings, positioned error not panic, nested repetition rejected |
| custom_keyword / custom_punctuation | DONE | Exact-ident + Joint adjacency, upstream messages |
| Printing (quote/ToTokens) | PARTIAL | Canonical print for type/path/generics/expr/pat/stmt/block/derive/meta; no general item printer, no ToTokens for arbitrary nodes |
| Parse trait / Parser / lookahead | PARTIAL | Fixed entry points + SynParseInput cursor; no user Parse impls, no peek/lookahead combinator API |
| Feature flags (derive/full/parsing/printing/visit/visit-mut/fold/clone-impls/extra-traits/proc-macro) | MISSING | One configuration, everything on; no proc-macro bridge (no Pirbaba proc-macro host exists to bridge to) |
| Clone / Debug / Eq / Hash (extra-traits) | MISSING | Handles are copyable addresses; no deep clone/eq/hash, no Debug print of nodes |
| Serde impls | N/A | Upstream syn 3.0.10 has no serde feature/impls (checked Cargo.toml + lib.rs) |
| syn-3 extras (Safety, gen fn, contracts) | PARTIAL | Frontmatter exact; gen fn verbatim fallback |
| Accept/reject strictness | PARTIAL | Permissive raw fallback; mutation mismatch 1236/2500 counted, parity not claimed |
| Distribution | MISSING | No registry publish/signing; prebuilt .prlib unproven at this size; path/git dependency only |
| Docs | PARTIAL | README/PARITY/API/DIFF/CHANGELOG current after Step 13 fixes; API reference is summary-level, not per-function |

## API inventory (measured, src/lib.prr)

- Handle types: **24** (`TokenStream`, `SynFile`, `SynItem`,
  `SynError`, `SynType`, `SynPath`, `SynGenerics`,
  `SynBound`, `SynExpr`, `SynPat`, `SynStmt`, `SynBlock`,
  `SynLit`, `SynUseTree`, `SynDeriveInput`, `SynMeta`,
  `SynAttribute`, `SynQuote`, `SynCustomKeyword`,
  `SynCustomPunctuation`, `SynParseInput`, `SynVisit`,
  `SynMetaIter`, `SynHooks`). Type names English only
  (no type alias in Pirbaba, CL1).
- Free functions `syn_*`: **226**, of which **47** are
  Banglish aliases (`*_koro`, `*_notun`, `*_dekho`, ...).
- Bangla functions: **35**. Bangla methods: **0**.
- Impl methods: **475** (CL36 cap ~512 incl. std),
  of which Banglish method aliases ~32 (`doirgho`, `nam`,
  `dhoron`, `lekha_koro`, ...); the rest English.
- Constants: **484** `sthir`, 9 Banglish + 9 Bangla
  (token kinds only); the rest `SYN_*` English.

So 1:1:1 holds for the main entry points (parse_*,
tokenize, quote/custom constructors, hook constructors)
and token-kind constants, and does **not** hold for the
full surface: roughly 226 English free functions vs 47
Banglish vs 35 Bangla, 475 mostly-English methods, 484
mostly-English constants. Closing that fully would add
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

**pirbaba-syn fixable**
- Item-level canonical printer.
- Attr records retained on expr/pat/type nodes (counted
  only today).
- Deep clone/eq/hash + Debug node print.
- parse_f64 correct rounding.
- XID ident validation; strictness tightening (breaking,
  needs freeze ruling first).
- Per-function API reference.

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

Do not tag 1.0 yet. Shortest honest path: user rules on
publish + freeze + 1:1:1, SY2 re-pin when its release
lands, then freeze+publish as its own gate with the
consumer proof as the release gate. Parser coverage is
not what is missing.
