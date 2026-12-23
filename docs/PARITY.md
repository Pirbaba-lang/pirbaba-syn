# Parity — pirbaba-syn vs syn 3.0.10 (upstream @7774c5a)

Current state (Step 17 harder fuzz evidence, package 0.16.0, requires
Pirbaba >= 0.13.1): lexer/TokenStream + AST items +
structured Type/Path/Generics + Expr/Stmt/Pat + literal
values + UseTree + DeriveInput/split_for_impl + visit
event stream + structured Meta/parse_args/LitStr::parse +
visit-mut/fold hooks + parse_nested_meta + frontmatter
(upstream-exact) + macro declarative + widened corpus and
seeded differential fuzz + parse_quote/custom tokens +
per-node hook registry (189/190/191 registrable) +
item/file canonical printer + node attr accessors +
clone/eq/hash/Debug free functions + correctly-rounded
float parsing + Unicode 16.0 XID validation + accept/reject strictness (mutation mismatch 0 on ten measured seeds).
1.0 verdict: NOT_READY — see [READINESS.md](READINESS.md)
for blockers by owner. This is not full syn parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated
test. MISSING = not implemented.

Scale check (measured at Step 1): upstream syn is ~51,809
LOC in `src/` (~28,722 hand-written + ~23,087 generated
trait impls), plus proc-macro2's lexer underneath. This
library covers the slice below in one file, `src/lib.prr`
(17,935 lines after Step 12).

| Area | Upstream API | Status | Step 1 scope / gap |
|---|---|---|---|
| Token stream | proc-macro2 `TokenStream`, `TokenTree` | PARTIAL | Handle + indexed access (`len`, `token_kind/text/extra`, spans, `group_stream`); no iterator protocol, no `FromStr` spelling (`syn_tokenize(src, err)`) |
| Ident | `Ident`, raw idents, keyword rejection | PARTIAL | Lexed incl. `r#raw` (extra flag); XID validation Unicode 16.0 DONE Step 15 (684/800 ranges, 3254 boundary codepoints exact vs unicode-ident 1.0.18); keyword-name rejection DONE Step 15 (raw r#kw legal, contextual words legal) |
| Lifetime | syn `Lifetime { apostrophe, ident }` | PARTIAL | First-class LIFETIME token (deviation: upstream is Punct+Ident); raw lifetimes `r#'a` missing |
| Literal | proc-macro2 `Literal`, syn `Lit` (9) | PARTIAL | All lexed forms + suffixes; Step 4 value layer: `value_string`/`value_bytes`/`value_char`/`value_byte`/`value_bool`, `suffix`, `base10_digits` (arbitrary precision), `parse_i64`/`parse_u64`/`parse_f64`, `syn_lit_*_new` constructors; raw str is its own kind (deviation), `LitStr::parse` MISSING |
| Punct | `Punct` + `Spacing::Joint/Alone` | PARTIAL | Deviation: one token per multi-char operator (`::`, `->`, `..=`, `<<=`, ...) instead of one Punct per char; extra = joint-adjacency flag |
| Group | `Group`, `Delimiter` | DONE | Nested `()` `[]` `{}`, child stream, inner-source text; `Delimiter::None` missing |
| Span | proc-macro2 `Span` | PARTIAL | Per-token start/end line/col/byte (col counts codepoints); no `Span::call_site`, join, or hygiene |
| Comments | discarded; doc → `#[doc = "..."]` | PARTIAL | Plain comments discarded (nested block comments); doc comments are DOC tokens (deviation) and become `doc` attributes in the AST layer |
| Errors | syn `Error` (span + message, combine) | PARTIAL | `SynError` kind/message/line/col/byte; no combine, no `to_compile_error` |
| Printing | `quote::ToTokens`, `TokenStream: Display` | PARTIAL | Token-level printing + canonical Type/Path/Generics/bound (Step 2), Expr/Pat/Stmt/Block (Step 3) and DeriveInput (Step 6) printing, spacing normalized; item/file canonical printing DONE Step 14 (syn_item_print/syn_file_print, quote differential + corpus print-file) |
| Parse entry | `parse_file`, `parse_str`, `Parser`, `Parse` trait | PARTIAL | `syn_parse_file`, `syn_tokenize`, `syn_parse_type/path/generics/bound`, `syn_parse_expr/pat/stmt/block` (Step 3), `syn_parse_lit/use_tree` (Step 4), `syn_parse_derive_input` (Step 6); no user `Parse` impls, no peek/lookahead API |
| File | `File { shebang, frontmatter, attrs, items }` | PARTIAL | Shebang/attrs/items done; frontmatter upstream-exact Step 9: syn 3.0.10 `Frontmatter` is an empty placeholder `parse_file` never populates (a `---` cargo fence is a parse error upstream and here); `syn_file_has_frontmatter`/`syn_file_frontmatter_text` mirror that, dump `frontmatter=none`, corpus snippet 30 proves error parity |
| Attributes | `Attribute`, `Meta` (Path/List/NameValue) | PARTIAL | Outer/inner, doc comments, structured `SynMeta`/`SynAttribute` handles (Step 8): kind/path/delimiter/style, nested meta list, name-value expr, require_*, parse_args selectors; records retained on items, fields, variants, members, generic params and nodes (attr(i) accessors); spans inside attrs approximate |
| Visibility | `Visibility` (Public/Restricted/Inherited) | DONE | `pub`, `pub(crate)` etc. with restricted-path text |
| Item: Use | `ItemUse`, `UseTree` (5) | DONE | Structured UseTree (Path/Name/Rename/Glob/Group, leading `::`, `self` in groups) + canonical print + flatten helper; detail text is the canonical print; raw capture fallback retained |
| Item: Fn | `ItemFn`, `Signature` | PARTIAL | Name, structured generics/where, structured inputs (receiver + typed args with structured `Pat` nodes, Step 3) + count, structured return type, const/async/unsafe/extern flags, structured body `Block` (Step 3, raw fallback) |
| Item: Struct | `ItemStruct`, `Fields` (3) | DONE | Named/tuple/unit, fields with name/type/vis/attrs/restricted-vis text + structured field type nodes and named-field default `Expr` nodes (Step 6), structured generics/where |
| Item: Enum | `ItemEnum`, `Variant` | DONE | Variants with attrs + fields kind, structured tuple/named fields (sub-members, Step 6) plus tuple payload node, discriminant text + structured discriminant `Expr` (Step 3) |
| Item: Impl | `ItemImpl` | PARTIAL | Structured generics/where, structured trait + self types, negative impl flag, members with structured nodes; raw-capture fallback keeps Step 1 text behaviour |
| Item: Trait | `ItemTrait` | PARTIAL | Structured supertrait bounds + where, members with structured nodes (assoc-type bounds/defaults, fn receiver/return) |
| Item: Const/Static | `ItemConst`, `ItemStatic` | DONE | Name (incl. `const _`), structured type node + type text, expr text + structured initializer `Expr` (Step 3), `static mut` flag |
| Item: Type | `ItemType` | DONE | Name, structured generics/where, assoc-type bounds, structured aliased type node |
| Item: Mod | `ItemMod` | DONE | Declaration and inline; inner items as full `SynItem` trees via `inner_count()` / `inner_item(i)` (Step 5; members remain the lossy converted view) |
| Item: Union | `ItemUnion` | DONE | Named fields like struct, structured field types/attrs/defaults |
| Item: Macro | `ItemMacro`, `macro_rules`, `macro name() {}` | PARTIAL | Name + body token text + delimiter; declarative `macro name(params) { body }` parses as Item::Verbatim exactly like upstream `parse_macro2` (Step 9) with `syn_item_is_macro_declarative`/`syn_item_macro_name/params/body/params_delim` accessors, corpus snippet 31; rules structure MISSING |
| Item: ExternCrate / ForeignMod | `ItemExternCrate`, `ItemForeignMod` | DONE | Rename text; abi text + foreign members |
| Item: TraitAlias | `ItemTraitAlias` | PARTIAL | Structured bounds + bounds text |
| Item: Verbatim | `Item::Verbatim` | DONE | Fallback capture to `;` / brace group |
| Generics | `Generics`, params, bounds, where | PARTIAL | Structured lifetime/type/const params (bounds, defaults), `for<>` binders, where type+lifetime predicates, precise capturing `use<...>`; generic-param attrs retained and printed (Step 6), predicate attrs counted, not kept; `split_for_impl` impl/ty/turbofish/where text (Step 6); no eq predicate upstream in 3.0.10 |
| Type | `Type` (15 variants) | PARTIAL | 14 variants structured + printed (array/fn-ptr/impl-trait/infer/macro/never/paren/path/ptr/reference/slice/trait-object/tuple/verbatim); `Group` (invisible delimiter) cannot arise from source text; type attrs counted, not kept; `dyn * Trait` not verbatim-captured |
| Path | `Path`, generic arguments | PARTIAL | Leading `::`, segments, `self`/`Self`/`super`/`crate`/`$crate`, qualified `<T as Trait>::Assoc` (qself + position), angle + turbofish + parenthesized Fn-sugar arguments, all 6 `GenericArgument` forms; parenthesized args attach in bound position only, like upstream |
| Expr | `Expr` (40 variants) | PARTIAL | 38/40 structured + printed (array/assign/async/await/binary/block/break/call/cast/closure/const/continue/field/for/if/index/infer/let/lit/loop/macro/match/method-call/paren/path/range/raw-addr/reference/repeat/return/struct/try/try-block/tuple/unary/unsafe/while/yield); `Group` (invisible delimiter) and `Verbatim` cannot arise from source text in this lexer (empty statement `;` yields a Verbatim node); attrs counted, not kept; macro tokens token-spaced |
| Pat | `Pat` (18 variants) | PARTIAL | 17/18 structured + printed (const/guard/ident/lit/macro/or/paren/path/range/reference/rest/slice/struct/tuple/tuple-struct/type/wild); `Verbatim` not produced; guard only in match-arm position like upstream; type ascription only in let/closure/fn-arg position |
| Stmt/Block | `Stmt`, `Block`, `Local` | PARTIAL | All 4 `Stmt` variants (local with let-else + type ascription, item, expr with semi flag, macro: brace, or paren/bracket with semi) + `Block`; item statements print token-spaced text; inner block attrs counted, not kept |
| DeriveInput | `DeriveInput`, `Data`, `Fields`, `Variant`, `split_for_impl` | PARTIAL | `syn_parse_derive_input` (struct/enum/union only, upstream data rules) + `SynItem::derive_input()`; data/fields kind, semi token, field/variant attrs/vis/types/defaults/discriminants, derive-path extraction, canonical print, split impl/ty/turbofish/where; attr records are path/tokens/meta, not structured `Meta`; see Step 6 deviations |
| Punctuated | `Punctuated<T,P>` | PARTIAL | Indexed access over params/args/bounds/elems/predicates; no iterator protocol, trailing punct not exposed |
| visit / visit-mut / fold | generated traversal traits (189 `visit_*`, 190 `visit_*_mut`, 191 `fold_*` methods) | PARTIAL | Step 7 event stream (187/189 kinds emitted; Frontmatter + TypeGroup/ExprGroup cannot arise from source, upstream included). Step 9 hooks: `syn_visit_each` (early stop + subtree pruning) and `syn_visit_prune` over the event stream with a `kaj(ctx, index, kind)` callback; visit-mut/fold token callback walk (`syn_visit_mut_*`, `syn_fold_hook_*` for file/expr/pat/type/path/derive_input/meta; keep/skip-group/replace/remove/stop/error, ctx classified by visit kind, reprint+reparse) + lifetime rename + meta ident rename. Step 12 per-node hook registry (SynHooks): one callback per kind id or upstream method name, registrable visit 189/189, visit_mut 190/190, fold 191/191, zero new impl methods; deviations: registry vs trait methods, source-range edit surgery, node hooks before token hooks, Vec never fires, macro tokens walked. Differential VISITMUT counts/hash vs real `syn::visit_mut` exact on corpus |
| clone/extra-traits | `Clone`, `Debug`/`Eq`/`Hash` impls | MISSING | Handles are copyable addresses; no deep clone/eq |
| parse_quote / custom_keyword / custom_punctuation | macros | PARTIAL | Step 11 runtime equivalents: `SynQuote` template handle (#name placeholders, repetition `#(#items),*`/`;*`/`*`/`+`/`?`, typed scalar+list bindings, render + parse as expr/type/pat/path/generics/bound/stmt/block/lit/meta/attribute/use-tree/derive-input/file/item, spanned error shift) and `SynCustomKeyword`/`SynCustomPunctuation` over a `SynParseInput` cursor (exact-ident peek, Joint punct peek, upstream `expected` messages, partial operator consumption). Deviations: parse failure is a positioned SynError, never upstream parse_quote! panic; binding values are token text; nested repetition rejected; spans template-relative |
| meta structured parsing | `Meta` helpers, `parse_args`, `LitStr::parse` | PARTIAL | Step 8: `syn_parse_meta`/`syn_parse_attribute`, `list_count`/`list_item` (Punctuated<Meta, Comma> shape), `parse_args_expr/type/lit/path` + path-list, `require_path_only/list/name_value` (upstream messages), `syn_lit_parse_expr/type/path/meta`; Step 9 `SynMetaIter` (next/remaining/reset, early stop) + `syn_meta_parse_nested` callback (stop/error actions, recurse for nested lists); no user `Parse` impls |
| Feature flags | derive/full/parsing/printing/visit/... | MISSING | One configuration: items + tokens + type/path/generics + expr/stmt/pat + lit values/use tree + derive input |
| syn-3 surface | frontmatter, `Safety`, `gen fn`, contracts | PARTIAL | Frontmatter upstream-exact (never populated in 3.0.10, Step 9); `gen fn` falls to verbatim |

## Step 2 deviations (documented, deliberate)

- Bound modifiers: upstream syn 3.0.10's
  `TraitBoundModifiers` is an empty struct; `[const]` /
  `const` bounds parse to `TypeParamBound::Verbatim`
  upstream, and there is no `~const` or `async` modifier
  field. Step 17 mirrors that exactly: `[const]`/`const`
  become verbatim bounds (printed token-spaced), while
  `~const`/`async` bounds reject like upstream. `?Sized` (`maybe`)
  and precise capturing `use<...>` are structured.
- Const arguments/defaults accept a negative literal
  (`const N: i32 = -1`) in addition to upstream's
  literal/ident/block forms.
- Bare trait objects (`Trait + Send`, `for<'a> Fn(...)`,
  `'a + Trait`) parse as `TraitObject` without `dyn`,
  matching upstream `Type` parsing.
- Generics/where/bounds text fields on items are now the
  canonical printed form of the structured nodes (Step 1
  kept raw token-spaced text); structured parse failure
  falls back to the Step 1 raw capture, so no item is lost.
- Attrs on types/params/predicates/args are counted on the
  node (`attr_count`), the attr records are not kept.

## Step 3 deviations (documented, deliberate)

- `Expr::Group` / `Expr::Verbatim` / `Pat::Verbatim` are
  not produced from source text (invisible delimiters do
  not exist in this lexer; upstream verbatim covers
  `builtin #...` and feature-gated forms). The one
  Verbatim node produced is the empty statement `;`.
- Attributes on expressions/patterns/statements/arms/fields
  are counted on the node (`attr_count`), records not kept
  (same as Step 2 types). Attrs before a binary expression
  attach to its leftmost atom, not the binary node.
- Macro expression/statement/pattern tokens print
  token-spaced (`vec![1 , 2]`), not canonicalized.
- Item statements keep the structured `SynItem` but print
  the captured token-spaced source text (no item printer).
- Negative literal patterns keep the signed text as the
  pat name; the child expr is the upstream-shaped
  `Unary(Neg, Lit)`.
- Closure parameters are single patterns (or-patterns need
  parentheses, like upstream); `let`/`for` patterns accept
  or-patterns permissively.
- Cast type parsing is speculative on `+` bounds so
  `x as i32 + 1` keeps `+` binary (upstream uses
  `ambig_ty(allow_plus = false)` in cast position); a bare
  trait object type with a non-bound after `+` now falls
  back to a path type instead of erroring.

## Step 4 deviations (documented, deliberate)

- Upstream `value()` unwraps because proc-macro2 already
  validated the token. Our lexer is permissive (invalid
  escapes lex fine), so value accessors validate and
  return `SYN_ERR_INVALID_LITERAL` with line/col/byte
  into the repr instead of panicking. Constructors
  (`syn_lit_int_new` etc.) likewise error instead of
  upstream's panic on an invalid repr.
- `parse_f64` is not correctly rounded for long digit
  strings (mantissa accumulates in f64, then scales by
  powers of ten; upstream uses Rust `FromStr`).
  `base10_digits` itself is exact at any precision.
- `value_bytes` also accepts str/char literals (UTF-8
  bytes); upstream has no such call. `value_string` on a
  C string returns the bytes without the NUL terminator.
- `syn_parse_lit` merges a leading `-` into int/float
  reprs (like `LitInt::new("-1")` and our const-arg
  deviation); upstream `parse_str::<Lit>` rejects it.
- Flatten: `a::{self}` flattens to `a`, glob leaves end
  in `::*`, renames come back separately
  (`flatten_rename`); upstream has no flatten helper.
- Use-item `count1` now counts idents inside groups too
  (Step 1 counted top-level tokens only).

## Step 5 differential harness

Canonical dump spec v1 (`tools/oracle` real syn 3.0.10 vs
`tools/dump` Pirbaba, byte-identical required). Spec,
normalizations, allowlist policy: [DIFF.md](DIFF.md).

Measured results (CI run 51036679086, commit 74844ab,
both jobs green):

- Corpus: 91 files, 37,952 lines, 1,229,229 bytes —
  24 hand-written snippet files
  (`tools/corpus/snippets/`) plus the top-level
  `src/*.rs` of the published syn 3.0.10 / quote 1.0.47 /
  proc-macro2 1.0.107 crates, fetched in CI and never
  committed.
- **Exact 91, allowlisted 0, divergent 0.** The allowlist
  (`tools/allowlist.txt`) is empty; no deviation is
  excused.
- Progression: first full compare exact 24 / divergent 67
  (run 51033137049) -> fix batch 1 exact 67 / divergent 24
  (51034606427) -> fix batch 2 exact 91 / divergent 0
  (51036679086).
- Regression held throughout: `run_tests.sh` 11/11,
  in-binary cases PASS 757/757 (696 at Step 5 start + 31
  batch-1 + 30 batch-2 regression cases).

Honest scope: this is exact-match on this corpus only,
under the canonical dump normalizations listed in
[DIFF.md](DIFF.md) — where this library has no accessor
yet, both sides emit the documented lossy encoding (next
section), so those fields are not proven equal. It is
not a claim of full syn parity, and constructs outside
the corpus are unmeasured by this harness.

Bug classes the harness found and the two fix batches
closed (genuine pirbaba-syn bugs, not oracle/spec
issues): FLAT indent (dump tool); statement macro
paren/bracket shape; empty-statement verbatim text;
let-else `EXPR Block` wrapper (dump tool); qself leading
colon; trait-alias dead branch; float trailing dot (`2.`,
plus body cascade); member mut/ref/subpattern printer;
item macro invocation shape (dump tool); doc-token range
text newline (`syntax_tree!` truncation, 16 files);
keyword+`!` macro misparse (21 files); block-expression
statement-boundary continuation; trailer call/index on
block expressions (tt.rs match body + fallback for-loop).

Remaining documented gaps after Step 5 were the Step 6
candidates at the end of this file; Step 6 (below) closed
the `DeriveInput` one.

## Step 5 deviations / gaps (dump-spec lossy encodings)

The harness compares exactly what both sides can emit.
Where this library has no accessor, the spec encodes the
lossy form and the gap is named here instead of faked:

- Where predicates: no predicate bound-text accessor (and
  the `for<>` binder only rides in the printed predicate),
  so `PREDTEXT` carries the whole predicate as tokens.
- GATs (assoc type/const/constraint with generics): no
  generics accessor, so `GAT` carries the whole generic
  argument as tokens, then the structured value/bounds.
- Qself on expr/pat path/struct/tuple-struct: only a
  HAS_QSELF flag (no position/type accessor), encoded
  `QSELF pos=-1` (Expr::Path also dumps the qself type
  tokens). Type::Path qself is exact.
- Method-call turbofish arguments: no accessor; only the
  `turbofish=` flag is dumped.
- Fn-pointer `for<>` lifetimes and closure `for<>`: no
  lifetimes accessor; `FOR` + binder tokens recovered from
  the printed form. Variadic fn-pointer argument name is
  likewise inaccessible (flag only). A variadic fn
  item/member loses its structured inputs entirely in the
  input parser (no `...` handling; count-only fallback), so
  the spec dumps no INPUT lines for such fns.
- Members (impl/trait/foreign): conversion drops flags
  (const/async/unsafe/default/extern, static mut), attrs,
  restricted-vis path and structured fn inputs, so member
  headers dump `flags=-`, no attr lines, and fn INPUT lines
  wrap canonical input tokens. Foreign
  static converts to a Const member; foreign type has no
  bounds/target node. Macro members lose name/delimiter
  (`MACRO none` + whole-invocation tokens); non-member
  sub-items (e.g. a struct inside an impl) dump as
  `MEMBER Item` + `DETAIL` tokens.
- Field/variant members carry no flags/attrs in the
  MEMBER section (name/vis/type, variant
  payload/discriminant only); since Step 6 their attrs
  are compared in the DERIVE subtree instead (below).
- Block inner attributes are omitted (counted, not kept;
  syn hoists fn/mod inner attrs onto the item).
- Macro item invocation shape: `macro name() {}` and macro
  invocation items keep only the last group / whole text
  and no delimiter, unlike `macro_rules!` (name + body +
  delimiter).
- Doc values are compared trimmed (spaces/tabs) for both
  `///` and `#[doc = "..."]` forms; upstream cannot tell
  the forms apart after parsing, and this library's
  attr-form value is trimmed to match.

## Step 6 DeriveInput

`SynDeriveInput` wraps the same item record as a
struct/enum/union `SynItem`, so conversion is a kind
check and the differential `DERIVE` subtree (inside every
struct/enum/union item tree, any depth) exercises the
same record the standalone parser produces. Covered:
attrs (doc comments as `doc` name-value), vis incl.
restricted path text, ident, generics + where nodes,
`Data` kind, `Fields` kind, `semi_token`, field/variant
accessors (attrs, vis, type node/text, named-field
default `Expr`, discriminant `Expr`/text), derive-path
extraction, canonical printing, and `split_for_impl`
(impl generics lifetimes-first with bounds and parameter
attrs kept and defaults stripped; ty generics bare
arguments; turbofish; where clause; empty params/where
print nothing; source trailing comma on the last printed
param kept, so `<T, 'a>` splits to `<'a, T,>` like
upstream punct reuse). Standalone parse follows upstream
data rules: only struct/enum/union (upstream error
message), union named-fields only, tuple-struct
where-clause after the parens, unnamed field defaults
rejected with upstream's message, trailing tokens an
error. `FieldModifiers` is empty upstream in 3.0.10, so
no mutability/safety surface exists to expose. Three
derive corpus snippets (25/26/27) join the differential
corpus. Measured (CI run 51040911016, commit 5175a6a,
both jobs green, Pirbaba 0.12.0 pinned): corpus 94
files / 38,153 lines / 1,232,687 bytes (27 snippets +
67 real files); **exact 94, allowlisted 0, divergent
0**; `run_tests.sh` 12/12; in-binary cases PASS 846/846
(757 regression + 89 new). First Step 6 compare (run
51040543343, commit a176d31) was exact 91 / divergent 3
and cases 845/846 — and, because CI then installed the
latest release, it ran on Pirbaba 0.13.0, published
mid-step; the fix batch pinned CI to 0.12.0 to finish
Step 6 as briefed before the separate 0.13.0 re-pin
slice. Fix-batch bugs were ours: where-clause trailing
comma dropped from split tokens, a corpus snippet using
precise capturing in a where bound (upstream rejects
it there), and a test expecting `where T: Clone(T);` to
reject (upstream parses `Clone(T)` as a parenthesized
bound, unit struct).

## Step 6 deviations (documented, deliberate)

- Attribute records are path + token text + meta kind,
  not structured `Meta`; derive-path extraction scans the
  derive list token text (canonical segments, leading
  `::` kept, segment arguments dropped) instead of
  parsing `Meta`/`Path` values. Deeper meta parsing
  (`parse_args`, `Meta` helpers, `LitStr::parse`) stays
  a later gate.
- Verbatim generics fallback (structured generics parse
  failed): impl generics prints the captured text, ty
  generics/turbofish print nothing because the parameters
  are unknown.
- A field type / default / discriminant may have text
  without a structured node (raw fallback); printing and
  the dump then use the text form.
- Keyword ident names are accepted permissively at name
  positions (existing item-parser behaviour; upstream
  rejects e.g. `struct fn {}`), and DeriveInput
  validation error positions are the parser position
  after the data group, not the exact field position.
- The file item parser stays permissive where
  DeriveInput is strict (unnamed field defaults, invalid
  union shapes in a file item); conversion of such an
  item yields the corresponding record view. Standalone
  `syn_parse_derive_input` enforces upstream's rules.
- Variant visibility is parsed and stored on the member
  record but not exposed as a DeriveInput variant
  property, matching upstream discarding it; the MEMBER
  dump hardcodes `vis=inherited` for variants.
- Canonical print is syn-style normalized spacing, not
  source bytes; attribute token printing canonicalizes
  spacing outside string literals (raw-string attr values
  with spaces before `,`/`)`/`(` are a known edge).
- Tuple-variant `variant_field_count` now counts tuple
  fields (Step 5 returned 0); member records grew to 24
  words to retain attrs/vis-text/defaults/fields-kind.

## Step 7 visit / fold

`SynVisit` event stream + fold subset (see the visit row
above and [API.md](API.md)). Deviations, deliberate:
event stream instead of `Visit` trait callbacks (no
overridable hooks, no pruning/early exit, whole walk
materialized); token-level fold instead of node-rebuilding
`Fold` (whole-identifier / whole-literal-repr matches in
the canonical printed form, macro tokens follow the
token rule); visit-mut and the rest of `Fold` MISSING.
Differential coverage is the `VISIT` dump section
(per-kind counts + kind-sequence hash, see
[DIFF.md](DIFF.md)) plus corpus snippet 28. Measured
(CI run 51056675219, commit f21327b, all three jobs
green, Pirbaba 0.13.0): corpus 95 files / 38,440 lines
/ 1,239,955 bytes, **exact 95, allowlisted 0, divergent
0** (VISIT section included; the oracle counts all 189
visit kinds, pirbaba-syn emits 187 — Frontmatter not
retained, TypeGroup/ExprGroup cannot arise from source
text — so exact means counts + sequence hash matched
on this corpus, where the non-emitted kinds do not
occur). Regression: `run_tests.sh` 14/14, in-binary
cases PASS 932/932 (846 + 86); SY1 probe
builds-and-runs, exit 0. Library 13,736 lines.

## Step 8 — Meta structured parsing

Structured `SynMeta` / `SynAttribute` handles close the
attr-record deviation: `syn_parse_meta` /
`syn_parse_attribute` (standalone; upstream has no
`Parse` impl for `Attribute`, ours parses exactly one
`#[...]`/`#![...]`), kind/path (canonical, leading `::`
kept)/delimiter (`SYN_DELIM_*`)/style
(`SYN_ATTR_OUTER/INNER`), nested meta list
(`list_count`/`list_item`, Punctuated<Meta, Comma>
shape — derive/cfg_attr/repr contents), name-value
`value_expr` (full Expr, syn 3) / `value_lit`,
`require_path_only/list/name_value` with upstream
messages, `parse_args_expr/type/lit/path` +
`parse_args_path_count/at` + generic
`syn_meta_parse_args(selector)` (`SYN_PARSE_AS_*`), and
`syn_lit_parse_expr/type/path/meta` (LitStr::parse;
suffix error after parse like upstream, inner spans
relative to the value text). Integration: `attr(i)` /
`attribute(i)` / `attr_inner(i)` on SynFile/SynItem/
SynDeriveInput, `member_attr`, `field_attr`,
`variant_attr`, `variant_field_attr`, node `attr(i)` on
SynType/Expr/Pat/Stmt/Block, `param_attr_count/param_attr`
on SynGenerics. Derive-path extraction still scans the
derive list token text (behaviour identical; structured
equivalent is `attr(i).parse_args_path_*`).
Differential harness gained a META subtree under every
ATTR (kind, delimiter, style, nested META_ITEM tree,
META_VALUE expr kind) plus corpus snippet 29 (meta
shapes). Deviations: handles materialize by re-parsing
record text, so spans inside attributes are approximate;
no closure-based `parse_nested_meta`/`syn::meta::parser`
(materialized list instead); permissive records
(`#[foo bar]`) keep record shape and dump META_ERROR
(real syn rejects the file outright).

## Step 9 candidates (user gate)

1. ~~visit / fold traversal~~ done in Step 7 as the
   event-stream + token-level fold subset above;
   visit-mut / full `Fold` hooks remain open.
2. ~~Meta structured parsing~~ done in Step 8 above;
   closure `parse_nested_meta` remains open.
3. Corpus widening / differential fuzzing (more snippets,
   generated cases, closing the Step 5 dump gaps above
   with real accessors).
4. ~~Pirbaba 0.13 re-pin~~ done as a labelled slice after
   the Step 6 close on 0.12.0 (floor now 0.13; run
   51041835777 green, exact 94/94, SY1 probe builds).
   Re-pin to the SY1 fix release when it ships (fix is
   on pirbaba-lang main `24eac849`; released 0.13.0
   still has the bug, workaround stays until then).
5. Freeze at 0.8.0 / registry publish + signing.

## Step 10: corpus widening + differential fuzz

Package 0.10.0, Pirbaba 0.13.1. No new API surface
except `SynPat::field_shorthand` and
`SynGenerics::param_default_expr`; the step widened
proof and fixed bugs the wider proof exposed
(match inner attrs, negative const args/defaults,
earlier-boundary rule scoping, Fn-bound return
without-plus, meta/derive/pat keyword strictness,
trailing-plus bounds, range-guard endpoint, gen
struct-literal vs gen-block, for-range body brace,
use-self flatten, doc name-value shapes).
Measured (CI run 51111121231, commit 222ab66, all
three jobs green): corpus 187 files / 66,905 lines /
2,290,829 bytes exact 187/187 allowlisted 0;
grammar fuzz seed 2026122201 exact 2500/2500;
mutation fuzz seed 2026122202 agree-accept exact
454 / divergent 0 / agree-reject 810 / mismatch
1236 (permissive 1235, strict 1) / crash 0;
cases 1074/1074, run_tests 16/16. See DIFF.md.
Remaining PARTIAL/MISSING unchanged in kind:
parse_quote/custom_keyword/custom_punctuation
MISSING; per-node fold/visit-mut hooks PARTIAL
(one hook + kind); Group/Verbatim from source not
produced; strict accept/reject parity NOT claimed
(permissive raw-text fallback, mutation mismatch
rate above is the counted signal); doc-token lexer
deviation unchanged (dump normalization only).

## Step 11: parse_quote / custom tokens

Package 0.11.0, Pirbaba 0.13.1. Runtime equivalents of
the three macros (Pirbaba has no macro shape for them):
`SynQuote` template handle with `#name` placeholders,
quote repetition `#(#items),*` / `;*` / `*` (separator
is one punct token; `+`/`?` quantifiers are a Pirbaba
extension beyond upstream quote), typed scalar/list
bindings validated by parsing, `render` (quote!
equivalent) and parse-as for expr/type/pat/path/
generics/bound/stmt/block/lit/meta/attribute/use-tree/
derive-input/file/item (exactly one item), spanned form
shifting error line/col. `SynCustomKeyword` /
`SynCustomPunctuation` handles over a `SynParseInput`
token cursor: exact-ident keyword peek (raw `r#` matches,
prefix never does), Joint punctuation peek (byte-adjacent
chars; spaced chars reject like upstream), upstream
`expected \`...\`` messages, partial consumption of a
maximal-munch operator (`%%` out of `%%=` leaves `=`
pending). Deviations: parse failure is a positioned
SynError, never upstream parse_quote!'s panic; binding
values are token text, not typed nodes; nested repetition
is rejected; unused bindings are allowed and counted;
spans are template-relative (spanned form shifts errors
only). Differential: 30 quote/custom cases vs real syn
(`--quote-cases` on both dumpers, no allowlist) exact
30/30 divergent 0, plus the 187-file corpus exact
187/187 and both fuzz seeds holding (grammar 2500/2500;
mutation 454/0/810/1236, crash 0) — CI run 51117888701,
commit ff35d5e, all three jobs green on Pirbaba 0.13.1;
cases 1134/1134, run_tests 17/17, library 16,787 lines.
Remaining PARTIAL/MISSING: per-node fold/visit-mut hooks
(one hook + kind); Group/Verbatim from source; clone/
extra-traits; feature flags; strict accept/reject parity
not claimed.

## Step 12: per-node hook registry

Package 0.12.0, Pirbaba 0.13.1. The last big PARTIAL —
one hook with kind in ctx instead of upstream's per-node
trait methods — is replaced by a registry table
(`SynHooks`): one raw callback per kind id, registered
by `SYN_VISIT_*` constant or upstream method name
(`visit_expr_binary` / `visit_ident_mut` /
`fold_lit_int` / bare suffix), with the kind<->name
table exposed (`syn_hook_method_name`,
`syn_hook_kind_from_name`, `lit_cstr`/`qself`
spellings). Zero new impl methods (475 before and
after; CL36 budget untouched) — every entry point is a
free function. Registrable coverage: visit 189/189,
visit_mut 190/190 (189 + Attributes), fold 191/191
(189 + Attributes + Vec). Emitted from source: 187 node
kinds (Frontmatter + Group kinds cannot arise, upstream
included) plus Attributes synthesised once per
consecutive attribute list in mut/fold mode; Vec is
registrable but never fires. Semantics: pre-order
firing where upstream's method would be entered, KEEP
recurses, SKIP does not descend, STOP/ERROR extensions,
same-kind re-register replaces, wrapper+variant both
fire. Visit runs over the event stream; visit-mut/fold
run node phase (source-range REPLACE/REMOVE edits,
outermost wins) then token phase (Ident/Lifetime/Lit
kinds/TokenStream/doc/punctuation), reprint+reparse,
edits counted. Deviations: registry table vs trait
methods; source-range surgery (subtree extent + one
closing delimiter) vs AST substitution; node hooks
before token hooks; meta entry token-phase only; macro
tokens walked. Differential: 16 hook cases vs real syn
per-node overrides (`--hook-cases`,
`scripts/hook_compare.sh`, no allowlist) exact 16/16
divergent 0, plus corpus 187/187, grammar fuzz
2500/2500, mutation 454/0/810/1236 crash 0, quote
30/30 — CI run 51123872671, commit 676465d, all three
jobs green on Pirbaba 0.13.1; cases 1182/1182,
run_tests 18/18, library 17,935 lines. Fix rounds were
own bugs: node edit ranges derived from spanned
descendants (node events carry no span), adjacent-only
closing delimiter, attribute list range by source
bracket scan.

## Step 13 candidates (user gate)

1. 1.0 readiness audit (honest DONE/PARTIAL/MISSING
   against a 1.0 bar, API freeze list, docs/API.md
   completeness, fresh-install consumer proof).
2. Freeze + registry publish/signing (needs the
   user's explicit gate; signing seed is his).
3. SY2 re-pin when the fix release lands.

## Step 15: Unicode 16.0 XID + strictness (2026-12-23)

- Ident/XID: Unicode 16.0 tables (XID_Start 684 ranges /
  141,246 cps; XID_Continue 800 / 144,522), boundary
  differential 3254 codepoints exact vs unicode-ident
  1.0.18 (oracle pin; lockfile had drifted to 1.0.27 =
  Unicode 18.0, now pinned). Keyword-name rejection at
  item/field/variant/generic/path/pat positions; raw
  idents and contextual words stay legal.
- Strictness PARTIAL recomputed: raw fallbacks removed
  across item layer; mutation mismatch seed 2026122202
  1236 (1235 permissive / 1 strict) -> 22 (22/0); fresh
  seed 2026122302 mismatch 35 (32/3). Accept/reject
  parity NOT claimed. Remainder is mostly expr/type
  permissive singletons by snippet class (docs/DIFF.md).
- Measured (CI run 51222543461 differential green):
  step15 3319/3319, step14 463/463, corpus 187/187 +
  print 187/187, grammar 2500/2500 both seeds, quote
  30/30, hooks 16/16, cases 1283/1283, lib 20,364
  lines / 869,425 bytes, impl methods 475.

## Step 16: strictness remainder (2026-12-23)

- Accept/reject strictness PARTIAL recomputed: mutation
  mismatch **0/2500 on all four measured seeds**
  (2026122202: 22 -> 0, agree-accept 456 / agree-reject
  2044; 2026122302: 35 -> 0, 403 / 2097; fresh
  2026122402: 27 -> 0, 419 / 2081; fresh 2026122502:
  3 -> 0, 436 / 2064; crash 0, agree-accept divergent
  0 everywhere). Parity claimed seed-scoped only; the
  row stays PARTIAL because four seeds are not a proof
  over all inputs and the API-shape gaps elsewhere in
  this matrix are unchanged.
- Classes closed: stray semicolons, keyword member
  names, array/repeat/const-arg junk, bare-type fn
  inputs/receivers, keyword path-segment arguments,
  qself double colon, malformed for-binder, tuple/match
  missing commas, slice-pat half-open ranges, closure
  opener junk, let or-pat, fn-pointer arg/ABI junk,
  closed range without end (tightened); restricted-vis
  leading colon, `let mut self`, empty bounds
  (generic/where/constraint/assoc), `...` range pat,
  static/const verbatim forms, `gen` meta segment
  (loosened to measured syn quirks). Bare-fn return
  without-plus fixed from fresh grammar seed divergence
  (precise-capture bounds after fn-ptr return).
- Measured (CI run 51235171022, all 4 jobs green,
  Pirbaba 0.13.1): corpus 187/187 + print 187/187,
  grammar 2500/2500 on four seeds, step16 66/66,
  step15 3319/3319, step14 463/463, quote 30/30,
  hooks 16/16, cases 1283/1283, lib 20,602 lines /
  879,815 bytes, impl methods 475.

## Step 17: harder fuzz evidence (2026-12-23)

- Evidence widened to **ten grammar + ten mutation
  seeds** (25,000 + 25,000 files): four legacy rounds
  unchanged plus six hard17 rounds (twelve rotating
  grammar families, ten rotating mutation operators,
  hard17 mismatch gated at zero). Grammar exact
  2500/2500 and mutation mismatch 0/2500 on every seed;
  parity claimed seed-scoped only, strictness row stays
  PARTIAL.
- Acceptance changes (package 0.16.0): late where
  clauses, const-verbatim items, auto trait, bare
  struct rest, definition-less type verbatim, empty
  lifetime bounds (loosened to syn); duplicate/
  out-of-order modifiers, let-else trailing-brace init,
  async/~const bounds, non-member items in impl/trait,
  variadic without comma, keyword macro names,
  Fn-sugar on keyword segments, non-index field
  literals (tightened to syn).
- Measured (CI run 51270231641, all 4 jobs green,
  Pirbaba 0.13.1): corpus 187/187 + print 187/187,
  step16 66/66, step15 3319/3319, step14 463/463,
  quote 30/30, hooks 16/16, cases 1328/1328, lib
  20,833 lines / 892,053 bytes, impl methods 475.
