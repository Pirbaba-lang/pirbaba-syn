# pirbaba-syn

A clone of [syn](https://github.com/dtolnay/syn) (the Rust
syntax parser, v3.0.10) written in
[Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Independent reimplementation for Pirbaba dogfooding;
behaviour / API-shape copy with attribution, no Rust source
copied, not affiliated with dtolnay. Every compiler/std
problem hit is logged in
[docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 15 Unicode 16 XID + strictness (package 0.14.0, requires Pirbaba >= 0.13.1;
1.0 verdict NOT_READY, see [docs/READINESS.md](docs/READINESS.md)) —
Rust lexer + TokenStream + AST item subset + structured
Type / Path / Generics + structured Expr / Stmt / Pat
(fn bodies as Block AST) + literal value layer +
structured UseTree + differential harness vs real syn +
DeriveInput / split_for_impl + visit event stream +
fold rename/replace subset + structured Meta/Attribute
parsing (parse_args, nested meta, LitStr::parse) +
visit hooks/pruning + visit-mut/fold callback hooks +
parse_nested_meta iterator/callback + frontmatter
(upstream-exact: syn 3.0.10 never populates it) +
macro declarative verbatim shape + widened real-crate
corpus and seeded grammar/mutation differential fuzz +
parse_quote template handle (placeholders + repetition)
and custom_keyword/custom_punctuation cursor tokens +
per-node hook registry (visit/visit-mut/fold callbacks
per node kind or upstream method name) + item/file
canonical printer + node attr accessors +
clone/eq/hash/Debug free functions + correctly-rounded
float parsing + Unicode 16.0 XID validation + item-layer
strictness (raw fallbacks removed) + per-function API
reference (1348/1348).**
Step 15 verdict (CI run 51222543461 differential job
green on Pirbaba 0.13.1; final all-jobs verdict in
docs/READINESS.md): step15 differential cases exact
**3319/3319** (3254 Unicode 16.0 XID boundary codepoints
+ 64 strictness accept/reject + header), step14 cases
**463/463**, corpus print-file exact **187/187**; hook
cases exact **16/16** divergent **0**; quote/custom
cases exact **30/30**; corpus **187 files / 66,905
lines** exact **187/187**, allowlisted **0**; grammar
fuzz seeds 2026122201 + 2026122301 exact **2500/2500**
each (crash 0); mutation fuzz seed 2026122202
agree-accept exact **455**, divergent **0**,
agree-reject **2023**, accept/reject mismatch **22**
(permissive 22, strict 0 — down from **1236** =
permissive 1235 + strict 1; counted not gated, remainder
by class in docs/DIFF.md), crash **0**; fresh mutation
seed 2026122302 agree-accept exact **404**, divergent
**0**, agree-reject **2061**, mismatch **35**
(permissive 32, strict 3), crash **0**; in-binary cases
**1283/1283** (1239 regression + 44 new), library
20,364 lines / 869,425 bytes (CL52 ~1MB cap, no split),
impl methods 475 (unchanged, CL36). Accept/reject
parity is NOT claimed: mismatch is measured, not zero.
1.0 verdict remains NOT_READY: every pirbaba-syn-fixable
blocker is closed or PARTIAL-labelled; publish/signing,
API freeze and 1:1:1 are user rulings, CL36/SY2/prebuilt
size are compiler-owned (docs/READINESS.md).
Scoped to this corpus and these fuzz seeds/templates —
not a universal parity claim. This is
not full syn parity. See [docs/PARITY.md](docs/PARITY.md)
for the honest DONE / PARTIAL / MISSING matrix and
[docs/API.md](docs/API.md) for the API reference.

One upstream subtlety shapes this repo: syn itself does not
own the lexer. `TokenStream` / `TokenTree` / `Group` /
`Punct` / `Literal` / `Span` are
[proc-macro2](https://github.com/dtolnay/proc-macro2)'s, and
syn layers the AST on top. This repo therefore reimplements
both layers' cores:

- **Lexer (proc-macro2 layer):** idents (incl. raw `r#`),
  lifetimes, literals (int/float/str/byte-str/c-str/raw
  string/char/byte, with suffixes), multi-char punct
  operators, nested groups `()` `[]` `{}`, plain comments
  discarded, doc comments as tokens, span per token
  (line/col/byte), positioned parse errors, TokenStream
  printing with re-lex roundtrip.
- **AST (syn layer, subset):** `syn_parse_file` — BOM and
  shebang handling, inner attributes, and items: `use`,
  `fn` signatures, `struct`, `enum`, `impl`, `trait`,
  `const`, `static`, `type` alias, `mod`, `union`,
  `macro_rules` / macro invocation, `extern crate`,
  foreign `extern` blocks, trait alias, verbatim fallback.
  Attributes (outer/inner, Meta path/list/name-value, doc
  comments), visibility (pub / pub(restricted) / inherited),
  fields/variants/members with names and types.
- **Type / Path / Generics (Step 2):** structured nodes with
  parse + canonical printing — every syn `Type` variant
  source syntax can produce (path incl. qualified
  `<T as Trait>::Assoc`, reference, ptr, slice, array,
  tuple, paren, never, infer, macro, bare fn, impl trait,
  trait object, verbatim), `Path` with angle/turbofish/
  parenthesized (Fn-sugar) arguments and all
  `GenericArgument` forms (lifetime, type, const, assoc
  type/const bindings, constraints), `Generics` params
  (lifetime/type/const with bounds and defaults), bounds
  (`?Sized`, `for<>`, precise capturing `use<...>`,
  verbatim `[const]`/`const`/`~const`/`async` like upstream
  syn 3.0.10), and where predicates. Integrated into items:
  fn inputs/receiver/return, struct/enum/union field types,
  impl trait/self/where, trait supertraits and assoc-type
  bounds/defaults, type-alias targets, const/static types.
  Standalone entry points `syn_parse_type` / `syn_parse_path`
  / `syn_parse_generics` / `syn_parse_bound`.
- **Expr / Stmt / Pat (Step 3):** structured expression,
  statement and pattern AST with canonical printing —
  precedence-climbing binary/cast/range/assign (syn's
  precedence table; comparison chaining is an error),
  closures (move/async/const/`for<>`, typed params, output
  type), if/else-if with let-chains, match arms with
  or-patterns and guards, while/for/loop with labels,
  break/continue/return/yield, async/const/unsafe/try
  blocks, struct literals with shorthand and `..rest`
  (forbidden in scrutinee position, like upstream),
  method calls with turbofish, index/field/await/try
  trailers, macro expressions; `let` statements with type
  ascription and let-else, item statements, brace-macro
  statements, expression statements with semi flag;
  patterns: ident (`ref`/`mut`/`@`), tuple/tuple-struct/
  struct/slice/or/range/reference/literal/macro/const-block.
  Integrated into items: fn bodies are `Block` AST,
  const/static initializers, enum discriminants, assoc
  const defaults and array lengths are `Expr` nodes, fn
  argument patterns are `Pat` nodes — raw-text fallback
  retained everywhere. Standalone `syn_parse_expr` /
  `syn_parse_pat` / `syn_parse_stmt` / `syn_parse_block`.
- **Literal values + UseTree (Step 4):** `SynLit` value
  layer mirroring syn `src/lit.rs` — `value_string`
  (LitStr/LitCStr/LitChar unescaping: simple escapes,
  `\xNN` with ASCII range rule, `\u{...}` scalar checks,
  line continuation, raw strings), `value_bytes`
  (LitByteStr/LitCStr, non-ASCII and C-string NUL
  rejected), `value_char` / `value_byte` / `value_bool`,
  `suffix`, `base10_digits` (arbitrary precision, radix
  prefixes), `parse_i64` / `parse_u64` / `parse_f64` with
  overflow errors, and `syn_lit_*_new` constructors that
  re-quote values. Invalid literals are error values
  (`SYN_ERR_INVALID_LITERAL`, positioned), never panics.
  Structured `UseTree` (Path/Name/Rename/Glob/Group,
  leading `::`, `self` in groups) with canonical printing
  and a flatten helper (tree → full paths + renames),
  integrated into use items. Standalone `syn_parse_lit` /
  `syn_parse_use_tree`; literals also reachable from
  `SynExpr::lit()`, `SynPat::lit()`, `TokenStream::token_lit()`.
- **Differential harness (Step 5):** both parsers dump the
  same canonical tree (dump spec v1) for the same file and
  the dumps must be byte-identical — `tools/oracle/`
  (`syn-oracle`, real syn 3.0.10, CI-only Rust tool) vs
  `tools/dump/` (`syn-dump`, Pirbaba, against this library),
  run by `scripts/diff_compare.sh` over 24 hand-written
  corpus snippets plus the real `src/*.rs` of the published
  syn / quote / proc-macro2 crates (fetched in CI, never
  committed). Every deliberate normalization (what is erased
  because this library has no accessor for it yet) and the
  allowlist policy are documented in
  [docs/DIFF.md](docs/DIFF.md). The harness also surfaced a
  real API gap, now fixed: inline `mod` inner items were
  only reachable as lossy members; `SynItem::inner_count()`
  / `inner_item(i)` return them as full `SynItem` trees.
  Measured (CI run 51036679086, commit 74844ab, both jobs
  green): corpus 91 files / 37,952 lines / 1,229,229 bytes
  (24 snippets + top-level `src/*.rs` of syn 3.0.10 /
  quote 1.0.47 / proc-macro2 1.0.107, fetched in CI);
  **exact 91, allowlisted 0, divergent 0** — byte-identical
  canonical dumps on this corpus, under the normalizations
  documented in [docs/DIFF.md](docs/DIFF.md) (allowlist
  empty). That is exact-match on this corpus only, not a
  claim of full syn parity. Regression: `run_tests.sh`
  11/11, in-binary cases PASS 757/757.
- **DeriveInput (Step 6):** the derive-macro consumer
  surface — `syn_parse_derive_input` (struct/enum/union
  only, upstream's stricter rules: union named-fields only,
  tuple-struct where-clause after the parens, unnamed field
  defaults rejected, field defaults on named fields kept as
  `Expr` nodes) plus `SynItem::derive_input()` conversion.
  `Data` kind, `Fields` kind (named/unnamed/unit),
  `semi_token`, field/variant accessors with attribute
  records (path/tokens/meta) and restricted visibility,
  derive-path extraction (`#[derive(Debug, serde::Serialize)]`
  → `Debug`, `serde::Serialize`), canonical printing, and
  `split_for_impl`: `impl_generics` (lifetimes first,
  defaults stripped, parameter attrs kept), `ty_generics`,
  `turbofish`, `where_clause` (empty params/where print
  nothing, like upstream). Field/variant/member attribute
  records are now retained library-wide. The differential
  harness gained a `DERIVE` subtree inside every
  struct/enum/union item (attrs, derive paths, split parts
  as token lines, fields/variants with attrs and defaults)
  and three derive corpus snippets; field/variant attrs are
  compared there even though the `MEMBER` section still
  omits them. Measured (CI run 51040911016, commit
  5175a6a, both jobs green, Pirbaba 0.12.0 pinned):
  corpus 94 files / 38,153 lines / 1,232,687 bytes
  (27 snippets + the same 67 real files); **exact 94,
  allowlisted 0, divergent 0**. Regression:
  `run_tests.sh` 12/12, in-binary cases PASS 846/846
  (757 Step 5 regression + 89 new).

- **Visit / fold (Step 7):** traversal over every parsed
  handle. Upstream syn's `Visit` is a trait with 189
  overridable methods; here `syn_visit_file` / `_item` /
  `_expr` / `_pat` / `_type` / `_path` / `_generics` /
  `_bound` / `_stmt` / `_block` / `_use_tree` /
  `_derive_input` / `_lit` materialize the same
  pre-order walk (wrapper event, variant event, then
  children) as a flat `SynVisit` event stream:
  `count()`, `kind(i)` / `depth(i)` / `line(i)` /
  `col(i)`, `name(i, out)` / `text(i, out)`,
  `count_kind(kind)`, `is_empty()`, `SYN_VISIT_*` kind
  constants and `syn_visit_kind_name`. Macro bodies are
  token streams, not parsed — no `Expr` events inside
  them, like upstream. The fold subset is token-level
  (documented deviation from upstream's node-rebuilding
  `Fold` trait): `syn_fold_rename_ident_file/expr/pat/
  type/path/derive_input` and
  `syn_fold_replace_lit_expr` rewrite whole identifiers
  / whole literal reprs in the canonical printed form
  and return the replacement count (-1 + error on an
  invalid new name). No visit-mut and no per-node fold
  hooks. The differential harness gained a `VISIT`
  section (per-kind counts + hash over the emitted kind
  sequence) and corpus snippet 28. Measured (CI run
  51056675219, commit f21327b, all three jobs green,
  Pirbaba 0.13.0): corpus 95 files / 38,440 lines /
  1,239,955 bytes; **exact 95, allowlisted 0, divergent
  0** (VISIT section included). Regression:
  `run_tests.sh` 14/14, in-binary cases PASS 932/932
  (846 Step 6 regression + 86 new); SY1 probe
  builds-and-runs, exit 0. Library 13,736 lines.

- **parse_quote / custom tokens (Step 11):** runtime
  equivalents of the three macros — `SynQuote` template
  handle (`#name` placeholders, repetition
  `#(#items),*`/`;*`/`*`/`+`/`?`, typed scalar/list
  bindings, render + parse as expr/type/pat/path/
  generics/bound/stmt/block/lit/meta/attribute/
  use-tree/derive-input/file/item; failure is a
  positioned SynError, never upstream parse_quote!
  panic) and `SynCustomKeyword`/`SynCustomPunctuation`
  over a `SynParseInput` cursor (exact-ident peek,
  Joint punctuation peek, upstream `expected` messages,
  partial operator consumption). Differential: 30
  quote/custom cases vs real syn in CI, no allowlist.

- **Per-node hook registry (Step 12):** upstream's 189
  `visit_*` / 190 `visit_*_mut` / 191 `fold_*`
  overridable methods as a registry table — `SynHooks`
  holds one callback per kind id, registered by
  `SYN_VISIT_*` constant or upstream method name
  (`visit_expr_binary`, `visit_ident_mut`,
  `fold_lit_int`), zero new impl methods (CL36).
  KEEP recurses, SKIP prunes the subtree, REPLACE/
  REMOVE edit in visit-mut/fold (node phase source-range
  edits + token phase), STOP/ERROR extensions.
  Differential: 16 hook cases vs real syn per-node
  overrides in CI, no allowlist.

## Quickstart (English)

Owned text comes back through `nijlekha` out-params (the
pirbaba-clap pattern). Lean imports only — Pirbaba caps
total impl methods at ~512 including std (clap CL36), so
import the std modules you need instead of `use std;`.

```pirbaba
byabohar alloc;
byabohar io;
byabohar string;
byabohar syn;

kaj mul() -> songkhya {
  dhoro bodlano err: SynError = syn_error_notun();
  dhoro bodlano file: SynFile = syn_parse_file(
    "pub struct Point { pub x: f64, pub y: f64 }", &bodlano err);
  jodi err.is_ok() == mittha { ferot 1; }
  dhoro bodlano item: SynItem = file.item(0);
  // item.kind() == SYN_ITEM_STRUCT, item.member_count() == 2
  ferot 0;
}
```

Banglish and Bangla entry points mirror the English ones
(1:1:1 law): `syn_token_koro` / `সিন_টোকেন_করো`,
`syn_file_parse_koro` / `সিন_ফাইল_পার্স_করো`,
`syn_type_parse_koro` / `সিন_টাইপ_পার্স_করো`,
`syn_path_parse_koro` / `সিন_পথ_পার্স_করো`,
`syn_generics_parse_koro` / `সিন_জেনেরিক্স_পার্স_করো`,
`syn_expr_parse_koro` / `সিন_এক্সপ্র_পার্স_করো`,
`syn_pat_parse_koro` / `সিন_প্যাটার্ন_পার্স_করো`,
`syn_stmt_parse_koro` / `সিন_স্টেটমেন্ট_পার্স_করো`,
`syn_block_parse_koro` / `সিন_ব্লক_পার্স_করো`,
`syn_lit_parse_koro` / `সিন_আক্ষরিক_পার্স_করো`,
`syn_use_tree_parse_koro` / `সিন_ব্যবহার_গাছ_পার্স_করো`, plus
Banglish method aliases (`doirgho`, `nam`, `dhoron`, ...). Type
names stay English because Pirbaba has no type alias
(pirbaba-clap CL1).

## Build & test

Verification is GitHub Actions CI only (workspace law): CI
pins released Pirbaba 0.13.1 (floor 0.13.1; Step 7 was
proven on pinned 0.13.0 first, then re-pinned in a
labelled slice — 0.13.1 ships the SY1 else-if-depth fix),
builds `examples/demo`, `tests/cases`
and `tools/dump`, runs `scripts/run_tests.sh`, and runs
the differential harness (`differential` job, see
[docs/DIFF.md](docs/DIFF.md)). A third `sy1-probe` job
(not a gate) reports whether the original unsplit SY1
dump_expr shape builds on 0.13.1. No Python anywhere in
this repo.

## License

MIT OR Apache-2.0, same as upstream syn
(`LICENSE-MIT`, `LICENSE-APACHE`).
