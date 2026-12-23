# API — pirbaba-syn Step 17 (0.16.0)

All entry points take a `&bodlano SynError` out-param:
`err.is_ok()` / `err.kind() == 0` on success; on failure
`err.kind()`, `err.message(out)`, `err.line()`, `err.col()`,
`err.byte()` locate the problem. Owned text is appended to
a caller-owned `nijlekha` out-param (clear it first with
`nijlekha_khali` when reusing). Handles are shared word
buffers; nothing is freed (epoch = process, pirbaba-clap
pattern).

## Entry points

| English | Banglish | Bangla | Upstream |
|---|---|---|---|
| `syn_tokenize(src, err) -> TokenStream` | `syn_token_koro` | `সিন_টোকেন_করো` | `parse_str::<TokenStream>` |
| `syn_parse_file(src, err) -> SynFile` | `syn_file_parse_koro` | `সিন_ফাইল_পার্স_করো` | `syn::parse_file` |
| `syn_parse_type(src, err) -> SynType` | `syn_type_parse_koro` | `সিন_টাইপ_পার্স_করো` | `parse_str::<Type>` |
| `syn_parse_path(src, err) -> SynPath` | `syn_path_parse_koro` | `সিন_পথ_পার্স_করো` | `parse_str::<Path>` |
| `syn_parse_generics(src, err) -> SynGenerics` | `syn_generics_parse_koro` | `সিন_জেনেরিক্স_পার্স_করো` | `parse_str::<Generics>` (+ optional where) |
| `syn_parse_bound(src, err) -> SynBound` | `syn_bound_parse_koro` | — | `parse_str::<TypeParamBound>` |
| `syn_parse_expr(src, err) -> SynExpr` | `syn_expr_parse_koro` | `সিন_এক্সপ্র_পার্স_করো` | `parse_str::<Expr>` |
| `syn_parse_pat(src, err) -> SynPat` | `syn_pat_parse_koro` | `সিন_প্যাটার্ন_পার্স_করো` | `parse_str::<Pat>` (multi/or) |
| `syn_parse_stmt(src, err) -> SynStmt` | `syn_stmt_parse_koro` | `সিন_স্টেটমেন্ট_পার্স_করো` | `parse_str::<Stmt>` |
| `syn_parse_block(src, err) -> SynBlock` | `syn_block_parse_koro` | `সিন_ব্লক_পার্স_করো` | `parse_str::<Block>` (braces required) |
| `syn_parse_lit(src, err) -> SynLit` | `syn_lit_parse_koro` | `সিন_আক্ষরিক_পার্স_করো` | `parse_str::<Lit>` |
| `syn_parse_use_tree(src, err) -> SynUseTree` | `syn_use_tree_parse_koro` | `সিন_ব্যবহার_গাছ_পার্স_করো` | `parse_str::<UseTree>` |
| `syn_parse_derive_input(src, err) -> SynDeriveInput` | `syn_derive_input_parse_koro` | `সিন_ডেরাইভ_ইনপুট_পার্স_করো` | `parse_str::<DeriveInput>` |
| `syn_error_notun() -> SynError` | `syn_bhul_notun` | — | — |
| `syn_item_kind_name(kind, out) -> bul` | — | — | `Item` variant name |
| `syn_type_kind_name(kind, out) -> bul` | — | — | `Type` variant name |
| `syn_expr_kind_name(kind, out) -> bul` | — | — | `Expr` variant name |
| `syn_pat_kind_name(kind, out) -> bul` | — | — | `Pat` variant name |
| `syn_lit_kind_name(kind, out) -> bul` | — | — | `Lit` variant name |
| `syn_use_kind_name(kind, out) -> bul` | — | — | `UseTree` variant name |
| `syn_data_kind_name(kind, out) -> bul` | — | — | `Data` variant name |
| `syn_fields_kind_name(kind, out) -> bul` | — | — | `Fields` variant name |
| `syn_visit_file/item/expr/pat/type/path/generics/bound/stmt/block/use_tree/derive_input/lit(handle) -> SynVisit` | — | — | `visit::Visit` traversal (Step 7, event stream) |
| `syn_visit_kind_name(kind, out) -> bul` | — | — | visit node name (`ExprBinary`, ...) |
| `syn_fold_rename_ident_file/expr/pat/type/path/derive_input(handle, old, new, out, err) -> songkhya` | — | — | `fold::Fold` subset: rename ident (Step 7) |
| `syn_fold_replace_lit_expr(expr, old_repr, new_repr, out, err) -> songkhya` | — | — | `fold::Fold` subset: replace literal repr (Step 7) |

## TokenStream

- `len()` / `doirgho()`, `is_empty()` / `khali_ki()`
- `token_kind(i)` — `SYN_TOK_IDENT/LIFETIME/LITERAL/PUNCT/GROUP/DOC`
- `token_text(i, out)` — source text (group: inner source;
  doc: comment body)
- `token_extra(i)` — group: delimiter (`SYN_DELIM_*`);
  literal: `SYN_LIT_*`; ident: 1 if raw; doc: 1 if inner;
  punct: 1 if joint-adjacent
- `token_start_byte/end_byte/line/col/end_line/end_col(i)`
  — span (1-based line/col, col counts codepoints)
- `group_stream(i)` / `dol_stream(i)` — child TokenStream
- `to_string(out)` / `lekha_koro(out)` — printed form,
  spacing normalized; re-lexing yields the same tokens
- `token_lit(i) -> SynLit` — literal token as a value
  handle (Step 4; `true`/`false` idents become bool)

## SynFile

- `item_count()` / `item_sonkha()`, `item(i) -> SynItem`
- `shebang(out) -> bul`
- `attr_count()`, `attr_path(i, out)`, `attr_tokens(i, out)`,
  `attr_meta(i)` — inner attributes (`SYN_META_*`)

## SynItem

- `kind()` / `dhoron()` — `SYN_ITEM_*`
- `name(out)` / `nam(out)` (empty for use/impl/foreign)
- `vis()` — `SYN_VIS_*`; `vis_text(out)` — restricted path
- `detail(out)` / `extra(out)` — per kind: use tree / fn
  inputs + return / struct-enum body text / impl self type
  + trait / trait bounds / const-static type + expr / type
  target (+ assoc bounds in `extra`) / macro body / foreign abi
- `generics(out)`, `where_clause(out)` — canonical printed
  params / predicates (Step 1 raw text on fallback)
- `flags()` — `SYN_FLAG_*` bits (const/async/unsafe/extern/
  mut/negative-impl/unit/tuple/named/inline-mod/default)
- `count1()` — inputs / fields / variants / members /
  use idents / macro delimiter; `count2()` — fn has body
- `line()`, `col()`, `start_byte()`, `end_byte()`
- `attr_count()`, `attr_path/tokens/meta(i)` — outer attrs
  (doc comments appear as path `doc`, meta name-value)
- `member_count()` / `sodossho_sonkha()`,
  `member_kind(i)` (`SYN_MEMBER_*`), `member_name(i, out)`,
  `member_type(i, out)`, `member_vis(i)`,
  `member_extra(i, out)` — fields, variants (extra =
  discriminant), impl/trait/foreign/mod members
- Step 6 structured: `derive_input() -> SynDeriveInput`
  (empty unless struct/enum/union), `member_vis_text(i, out)`,
  `member_attr_count(i)`, `member_attr_path/tokens/meta(i, j)`
  (field/variant/member attribute records, retained since
  Step 6), `variant_fields_kind(i)` (`SYN_FIELDS_*`),
  `variant_field_vis/vis_text(i, j)`; tuple-variant
  `variant_field_count(i)` now counts the tuple fields
  (Step 5 returned 0 there)
- Step 5 structured: `inner_count()`,
  `inner_item(i) -> SynItem` — inline body sub-items as
  full item trees (mod inner items; impl/trait/foreign
  bodies share the parse). 0 / empty handle when the item
  has no inline body (e.g. `mod m;`). The member accessors
  above remain the lossy converted view.
- Step 4 structured: `use_tree() -> SynUseTree`,
  `use_leading_colon() -> bul` (use items; `detail` is
  the canonical printed tree)
- Step 3 structured: `body_block()` (fn body `SynBlock`),
  `expr_node()` (const/static initializer), `input_pat(i)`
  (fn argument pattern), `member_expr_node(i)` (variant
  discriminant / assoc const default),
  `member_body_block(i)` (member fn body)
- Step 2 structured: `generics_node()`, `where_node()`
  (-> `SynGenerics`), `type_node()` (fn return / const
  type / alias target / impl self), `trait_type_node()`,
  `bound_count/kind/text/path(i)` (supertraits / trait
  alias / assoc bounds), `input_count/kind/name/type/text(i)`
  (fn args incl. receiver), `member_type_node(i)`,
  `member_generics/where(i)`, `member_bound_count/text(i, j)`,
  `member_input_count/text(i, j)` (member fn args),
  `variant_field_count(i)`, `variant_field_name/type(i, j, out)`,
  `variant_field_type_node(i, j)`

## SynType

- `kind()` / `dhoron()` — `SYN_TYPE_*`; `flags()` —
  `SYN_NFLAG_*`; `attr_count()`; `is_empty()`
- `to_string(out)` / `lekha_koro(out)` — canonical printed
  form; re-parsing it yields the same structure
- `elem()` — array/slice/paren/group/reference/ptr element
- `path()` — path/macro types; `lifetime(out)` — reference
  lifetime; `text(out)` — array length / verbatim / abi;
  `macro_tokens(out)` — macro delimiter + tokens
- `bound_count()`, `bound_kind(i)` (`SYN_BOUND_*`),
  `bound_text(i, out)`, `bound_path(i)` — impl trait /
  trait object bounds
- `elem_count()`, `elem_at(i)`, `input_name(i, out)`,
  `output()` — tuple elements / fn-pointer inputs + output
- `qself_type()`, `qself_position()` — qualified paths
- `len_expr()` — structured array length `SynExpr` (Step 3)

## SynPath

- `to_string(out)`, `leading_colon()`, `segment_count()`,
  `segment_name(i, out)`, `segment_args_kind(i)`
  (`SYN_ARGS_NONE/ANGLE/PAREN`), `segment_turbofish(i)`
- `arg_count(i)`, `arg_kind(i, j)` (`SYN_GARG_*`),
  `arg_name(i, j, out)`, `arg_text(i, j, out)`,
  `arg_type(i, j)` (type/assoc value/Fn input),
  `arg_expr(i, j)` (const generic argument `SynExpr`, Step 3),
  `arg_bound_count/text(i, j, k, out)` (constraints),
  `output(i)` (Fn-sugar return)
- `get_ident(out) -> bul`, `is_ident(name) -> bul`

## SynGenerics

- `to_string(out)` — `<params>` plus where clause when
  present; `where_to_string(out)`, `where_node()`
- `param_count()`, `param_kind(i)` (`SYN_PARAM_*`),
  `param_name/text(i, out)`, `param_bound_count(i)`,
  `param_bound_text(i, j, out)`, `param_default_type(i)`,
  `param_type(i)` (const param), `param_default_text(i, out)`
- `where_count()`, `predicate_kind(i)` (`SYN_PRED_*`),
  `predicate_text(i, out)`, `predicate_type(i)`,
  `predicate_bound_count(i)`

## SynBound

- `kind()` (`SYN_BOUND_*`), `flags()`, `to_string(out)`,
  `path()`, `lifetime(out)`, `captured_count()`,
  `captured_name(i, out)` (precise capturing),
  `lifetimes_text(out)` (`for<...>` binder)

## SynExpr

- `kind()` / `dhoron()` — `SYN_EXPR_*` (upstream order,
  40 variants); `flags()` — `SYN_NFLAG_*` + `SYN_EFLAG_*`
  (move/async/const closure, closed range, struct rest,
  turbofish, has-else); `attr_count()`; `is_empty()`
- `to_string(out)` / `lekha_koro(out)` — canonical printed
  form; re-parsing it yields the same structure (macro
  tokens print token-spaced)
- `name(out)` / `label(out)` — field/method name, literal
  text, loop/break/continue label; `op(out)`, `binop()`
  (`SYN_BINOP_*`), `unop()` (`SYN_UNOP_*`), `lit_kind()`
  (`SYN_LIT_*` incl. `SYN_LIT_BOOL`)
- `child1()` / `child2()` — primary/secondary child expr
  (lhs/rhs, base/index, inner, cond/else, scrutinee,
  range start/end, repeat elem/len, struct rest)
- `elem_count()`, `elem_at(i)` — array/tuple elements,
  call/method arguments
- `path()` — path/struct/macro path; `macro_tokens(out)`
- `type_node()` — cast target / closure output type
- `pat()` — for/let pattern; `block()` — block-like body
  (if: then branch); `else_expr()` — if else branch
- `arm_count()`, `arm_pat(i)`, `arm_body(i)`, `arm_text(i, out)`
  — match arms (guard is `SYN_PAT_GUARD` pat)
- `field_count()`, `field_name(i, out)`, `field_expr(i)`,
  `field_shorthand(i)`, `has_rest()`, `rest_expr()` —
  struct literal
- `param_count()`, `param_pat(i)` — closure inputs
  (`SYN_PAT_TYPE` when typed)
- `lit() -> SynLit` — literal expression value (Step 4)

## SynPat

- `kind()` / `dhoron()` — `SYN_PAT_*` (18 variants);
  `flags()` (ref/mut, leading or, struct rest, closed
  range); `attr_count()`; `to_string(out)`; `name(out)` —
  binding/literal name
- `child()` — subpattern/inner; `elem_count()`,
  `elem_at(i)` — or cases, tuple/slice/tuple-struct elems
- `path()`, `guard_expr()`, `type_node()` (ascription),
  `range_start()` / `range_end()` (endpoint `SynExpr`s,
  upstream shape), `block()` (const block)
- `field_count()`, `field_name(i, out)`, `field_pat(i)`,
  `has_rest()` — struct pattern
- `lit() -> SynLit` — literal pattern value (Step 4;
  negative literals keep the signed repr)

## SynStmt

- `kind()` — `SYN_STMT_LOCAL/ITEM/EXPR/MACRO`; `semi()`;
  `attr_count()`; `to_string(out)` (item statements print
  token-spaced source text)
- `pat()`, `init_expr()`, `else_block()` — local let
  (type ascription is a `SYN_PAT_TYPE` pat)
- `expr()` — expression statement; `item()` — item
  statement's `SynItem`; `path()` — macro statement path

## SynBlock

- `stmt_count()`, `stmt_at(i)`, `attr_count()` (inner
  attrs), `to_string(out)`, `is_empty()`

## SynLit (Step 4)

Fallible accessors take `&bodlano SynError`: cleared on
success, `SYN_ERR_INVALID_LITERAL` with line/col/byte
into the repr on failure (invalid escape, bad `\x`/`\u`,
non-ASCII byte, C-string NUL, invalid suffix/digits,
overflow, wrong kind). Upstream `value()` unwraps; we
return the error instead — see docs/PARITY.md.

- `kind()` / `dhoron()` — `SYN_LIT_*` (str/byte-str/c-str/
  raw-str/char/byte/int/float/bool/verbatim); `is_empty()`,
  `line()`, `col()`, `text(out)` — repr as written
- `suffix(out, err) -> bul` — ident suffix ("" for
  bool/verbatim); validates the literal
- `value_string(out, err) -> bul` — LitStr/LitCStr
  (no NUL terminator) / LitChar value as UTF-8 text
- `value_bytes(out, err) -> bul` — LitByteStr/LitCStr
  bytes, LitByte single byte, str/char UTF-8 bytes
- `value_char(err) -> songkhya` — codepoint, -1 on error
- `value_byte(err) -> songkhya` — byte, -1 on error
- `value_bool(err) -> bul` — check err for false-vs-error
- `base10_digits(out, err) -> bul` — LitInt/LitFloat
  digits (arbitrary precision, radix prefixes resolved,
  underscores removed, exponent `+` dropped)
- `parse_i64(err) -> songkhya`,
  `parse_u64(err) -> osongkhya64`,
  `parse_f64(err) -> doshomik64` — correctly rounded
  (Step 14); overflow is infinity, like upstream
- Constructors (value → repr, re-quoted):
  `syn_lit_str_new(value)`, `syn_lit_byte_str_new(bytes)`,
  `syn_lit_c_str_new(value, err)` (NUL is an error),
  `syn_lit_char_new(codepoint, err)`,
  `syn_lit_byte_new(byte, err)`, `syn_lit_bool_new(value)`,
  `syn_lit_int_new(repr, err)`, `syn_lit_float_new(repr, err)`

## SynUseTree (Step 4)

- `kind()` / `dhoron()` — `SYN_USE_PATH/NAME/RENAME/GLOB/
  GROUP`; `is_empty()`, `leading_colon() -> bul`
- `name(out)` / `nam(out)` — Path/Name/Rename ident;
  `rename(out)` — Rename target (incl. `_`)
- `child() -> SynUseTree` — Path subtree;
  `item_count()`, `item_at(i)` — Group items
- `to_string(out)` / `lekha_koro(out)` — canonical print
- `flatten_count()`, `flatten_path(i, out) -> bul`,
  `flatten_rename(i, out) -> bul` — leaves as full paths
  (`a::{self}` → `a`, glob → `a::*`, leading `::` kept)

## SynDeriveInput (Step 6)

Upstream `DeriveInput` / `Data` / `Fields` / `Variant`
(syn `src/derive.rs` + `src/data.rs`). Parse accepts
exactly struct/enum/union with upstream's rules (union
named-fields only; tuple-struct where-clause after the
parens; unnamed field defaults rejected with upstream's
message; named field defaults kept as `Expr` nodes;
`FieldModifiers` is empty upstream, so no mutability).
Trailing tokens are an error. `SynItem::derive_input()`
converts a parsed struct/enum/union item (same record).

- `is_empty()`, `data_kind()` / `data_dhoron()`
  (`SYN_DATA_STRUCT/ENUM/UNION`), `name(out)` / `nam(out)`,
  `vis()`, `vis_text(out)`
- `attr_count()`, `attr_path/tokens/meta(i)` — outer attrs
  (doc comments as path `doc`, meta name-value)
- `derive_count()`, `derive_path(i, out) -> bul` — derive
  list paths in order, canonical (`Debug`,
  `serde::Serialize`); multiple `#[derive(...)]` accumulate
- `generics_node()`, `where_node()` -> `SynGenerics`
- `fields_kind()` — `SYN_FIELDS_NAMED/UNNAMED/UNIT`
  (struct/union; 0 for enum); `semi_token() -> bul`
  (tuple/unit struct)
- Struct/union fields: `field_count()`,
  `field_name(i, out)` (empty for tuple fields),
  `field_vis(i)`, `field_vis_text(i, out)`,
  `field_type_node(i)`, `field_type_text(i, out)`,
  `field_attr_count(i)`, `field_attr_path/tokens/meta(i, j)`,
  `field_has_default(i)`, `field_default_expr(i)`,
  `field_default_text(i, out)`
- Enum variants: `variant_count()`, `variant_name(i, out)`,
  `variant_fields_kind(i)`, `variant_attr_count(i)`,
  `variant_attr_path/tokens/meta(i, j)`,
  `variant_discriminant_expr(i)`,
  `variant_discriminant_text(i, out)`, and per variant
  field the `variant_field_*` mirrors of the field
  accessors above (`variant_field_count/name/vis/vis_text/
  type_node/type_text/attr_count/attr_path/attr_tokens/
  attr_meta/has_default/default_expr/default_text`)
- `split_for_impl` parts (append canonical text):
  `impl_generics(out)` — lifetimes first, bounds and
  parameter attrs kept, defaults stripped;
  `ty_generics(out)` / `type_generics(out)` — bare
  arguments; `turbofish(out)` — `::<...>`; empty params
  print nothing in all three; `where_clause(out)` —
  `where ...`, nothing when no predicates
- `to_string(out)` / `lekha_koro(out)` — canonical print
  (attrs, vis, keyword, generics, data with the
  where-clause in syntactic position); re-parsing it
  yields the same structure

## SynVisit + fold (Step 7)

Upstream `syn::visit::Visit` is a trait: the caller
overrides any of 189 `visit_*` methods and the generated
walk calls them in pre-order (wrapper first, then the
variant, then children in struct-field order — `Expr`,
`ExprBinary`, left subtree, `BinOp`, right subtree).
Pirbaba has no trait-object callback shape that fits
this handle API, so the walk is materialized as a flat
event stream instead (documented deviation; same order,
same node set):

- Entry points take a parsed handle by reference:
  `syn_visit_file(&file)`, `syn_visit_item(&item)`,
  `syn_visit_expr(&expr)`, `syn_visit_pat(&pat)`,
  `syn_visit_type(&ty)`, `syn_visit_path(&path)`,
  `syn_visit_generics(&generics)`,
  `syn_visit_bound(&bound)`, `syn_visit_stmt(&stmt)`,
  `syn_visit_block(&block)`,
  `syn_visit_use_tree(&tree)`,
  `syn_visit_derive_input(&derive)`,
  `syn_visit_lit(&lit)` — each `-> SynVisit`. An empty
  handle (e.g. `derive_input()` of a fn item) yields an
  empty stream.
- `count()` — number of events; `is_empty() -> bul`
- `kind(i)` — `SYN_VISIT_<UPPER_SNAKE>` constant for the
  upstream node type (`SYN_VISIT_EXPR_BINARY`,
  `SYN_VISIT_IDENT`, `SYN_VISIT_ATTRIBUTE`, ...), ids in
  upstream alphabetical order;
  `syn_visit_kind_name(kind, out) -> bul` prints the
  upstream name (`ExprBinary`)
- `depth(i)` — nesting depth of the event (root = 0)
- `name(i, out) -> bul` — the node's identifier where it
  has one (ident, item/derive/field name, ...), empty
  otherwise; `text(i, out) -> bul` — the node's text
  (canonical printed form / literal repr / lifetime)
- `line(i)` / `col(i)` — 1-based span start of the node
- `count_kind(kind)` — events of one kind in the stream
- Macro token streams are not parsed: a macro
  invocation emits `Macro` (and its path) but no events
  for the tokens inside, matching upstream. There is
  no visit-mut; see fold for the mutation subset.

Fold subset (upstream `syn::fold::Fold` rebuilds the
tree through overridable per-node methods; here it is a
token-level rewrite over the handle's canonical printed
form — documented deviation, whole-token matches only):

- `syn_fold_rename_ident_file(&file, old, new, out, err)`,
  `..._expr`, `..._pat`, `..._type`, `..._path`,
  `..._derive_input` — rename every whole identifier
  `old` to `new`, append the rewritten canonical text
  to `out` (clear it first when reusing), return the
  replacement count. No match is count 0 with the
  unchanged text, not an error. An invalid `new`
  identifier returns -1 with `err` set.
- `syn_fold_replace_lit_expr(&expr, old_repr, new_repr,
  out, err)` — replace every literal whose repr equals
  `old_repr` with `new_repr`; same count/error contract.
- No other fold entry points and no per-node hooks yet;
  renaming inside macro token streams follows the
  token-level rule above, unlike upstream `Fold`, which
  does not descend into macro tokens.

## Constants

Token/literal/item/visibility/meta/member/error/flag,
Step 2 type/args/generic-arg/param/bound/predicate/arg/node-
flag, Step 3 expr/pat/stmt/binop/unop/eflag, Step 4
use-tree, Step 6 data/fields and Step 7 `SYN_VISIT_*`
visit-kind constants
are `SYN_*` in English, with Banglish
(`token_porichoy`, ...) and Bangla (`টোকেন_পরিচয়`, ...)
aliases for the token kinds. Type names stay English —
Pirbaba has no type alias (pirbaba-clap CL1).

## Attributes / Meta (Step 8)

- `syn_parse_meta(src, err) -> SynMeta` — `parse_str::<Meta>`
  (Banglish `syn_meta_parse_koro`, Bangla
  `সিন_মেটা_পার্স_করো`); trailing tokens are an error.
  `syn_parse_attribute(src, err) -> SynAttribute` parses
  exactly one `#[...]` / `#![...]` (upstream has no
  `Parse` impl for `Attribute`).
- `SynMeta`: `kind()` (`SYN_META_PATH/LIST/NAME_VALUE`),
  `is_path/is_list/is_name_value`, `is_inner`,
  `is_doc_comment`, `delimiter()` (`SYN_DELIM_*`),
  `path_text(out)` (canonical, leading `::` kept),
  `path() -> SynPath`, `tokens_text(out)` (list inner /
  name-value value text), `to_string(out)`.
- Nested meta: `list_count(err)` / `list_item(i, err)`
  (Punctuated<Meta, Comma> shape; empty list = 0,
  trailing comma ok, empty segment = error).
- Name-value: `value_expr(err)` (full Expr, syn 3),
  `value_lit(err)`.
- `require_path_only/list/name_value(err) -> bul` —
  upstream messages.
- parse_args: `parse_args_expr/type/lit/path(err)`,
  `parse_args_path_count(err)` / `parse_args_path_at(i,
  out, err)`, generic `syn_meta_parse_args(&meta,
  SYN_PARSE_AS_*, err)`. Path/name-value attrs error
  with upstream messages.
- `SynAttribute`: `style()` (`SYN_ATTR_OUTER/INNER`),
  `is_inner`, `meta()`, `path_text(out)`, `to_string(out)`.
- Integration: `attr(i) -> SynMeta`, `attribute(i)`,
  `attr_inner(i)` on SynFile/SynItem/SynDeriveInput;
  `member_attr(i, j)`, `field_attr(i, j)`,
  `variant_attr(i, j)`, `variant_field_attr(i, j, k)`;
  node `attr(i)` on SynType/SynExpr/SynPat/SynStmt/
  SynBlock; `param_attr_count(i)` / `param_attr(i, j)`
  on SynGenerics.
- `syn_lit_parse_expr/type/path/meta(&lit, err)` +
  `syn_lit_parse_as(&lit, SYN_PARSE_AS_*, err)` —
  LitStr::parse equivalents (string/raw-string lits
  only; suffix errors after a successful parse, like
  upstream; inner spans relative to the value text).

## Hooks, frontmatter, macro declarative (Step 9)

Callback shape everywhere: `kaj(ctx, index, kind) ->
songkhya` returning an action constant (`SYN_MUT_KEEP`
0, `SYN_MUT_SKIP` 1, `SYN_MUT_REPLACE` 2,
`SYN_MUT_REMOVE` 3, `SYN_MUT_STOP` 4, `SYN_MUT_ERROR`
5; `SYN_FOLD_*` aliases). `ctx` is a word buffer the
library fills before each call; read it with the
`syn_*_ctx_*` helpers, never raw words.

- Frontmatter: `syn_file_has_frontmatter(&file) -> bul`
  (always false on parsed files — syn 3.0.10 never
  populates `File.frontmatter`; a `---` fence is a
  parse error), `syn_file_frontmatter_text(&file, out)
  -> bul`. Banglish `syn_file_frontmatter_ache`, Bangla
  `সিন_ফাইল_ফ্রন্টম্যাটার_আছে`.
- Macro declarative: `macro name(params) { body }` is
  an Item::Verbatim item (upstream `parse_macro2`);
  `syn_item_is_macro_declarative(&item)`,
  `syn_item_macro_name/params/body(&item, out)`,
  `syn_item_macro_params_delim(&item)`.
- Visit hooks: `syn_visit_each(&visit, cb) -> delivered`
  (STOP ends early, SKIP prunes the subtree),
  `syn_visit_prune(&visit, cb) -> SynVisit` (materialized
  pruned stream). Ctx: `syn_visit_ctx_kind/depth/index/
  line/col/name/text`. Banglish `syn_visit_protteke`,
  `syn_visit_chhantai_koro`.
- Visit-mut / fold hooks (token callback walk, ctx
  classified by visit kind: ident, lifetime, literal
  kinds, token-stream group, doc meta; punct kind 0):
  `syn_visit_mut_file/expr/pat/type/path/derive_input/meta
  (&node, cb, out, err) -> edits | -1` and the same set
  as `syn_fold_hook_*`. Actions: KEEP, SKIP (group kept
  whole, no descent), REPLACE (set replacement first
  with `syn_mut_ctx_replace(ctx, "...")` /
  `syn_fold_ctx_replace`), REMOVE, STOP (rest unchanged),
  ERROR (-1 + err). Output reprinted and reparsed;
  reparse failure is -1 with `out` untouched. Ctx:
  `syn_mut_ctx_kind/depth/occurrence/token_kind/
  delimiter/text` (+ `syn_fold_ctx_*` aliases).
- Fold convenience: `syn_fold_rename_lifetime_type/expr/
  file(&node, "'a", "'b", out, err)`,
  `syn_fold_rename_ident_meta(&meta, old, new, out, err)`.
- Nested meta: `syn_meta_iter(&meta, err) -> SynMetaIter`
  with `count/index/remaining/reset/next(err)` (empty
  handle at end, err ok; Banglish `poroborti`,
  `syn_meta_iter_koro`); `syn_meta_parse_nested(&meta,
  cb, err) -> delivered | -1` (STOP = early success,
  ERROR = -1; recurse on list items for nesting). Ctx:
  `syn_meta_ctx_index/kind/meta/path`. Banglish
  `syn_meta_nested_parse_koro`, Bangla
  `সিন_মেটা_নেস্টেড_পার্স_করো`.

## parse_quote / custom tokens (Step 11)

Pirbaba has no `parse_quote!` macro shape, so the
equivalent is a runtime template handle. Template text
uses quote interpolation syntax: `#name` scalar
placeholders and repetition `#(#items),*` (separator
optional, quantifier `*`; `+` / `?` quantifiers are a
Pirbaba extension — upstream quote repetition is `*`
only, with `?`-style optionality via Option
interpolation).

- `syn_quote_new(template, err) -> SynQuote` (Banglish
  `syn_quote_notun`, Bangla `সিন_কোট_নতুন`);
  `syn_quote_spanned_new(template, line, col, err)` —
  parse_quote_spanned equivalent (error line/col shifted
  by the base span; node spans stay template-relative).
- Bindings (values are token text): `bind(name, value,
  err)` and typed `bind_as(name, value,
  SYN_QUOTE_BIND_IDENT/TYPE/EXPR/LIT/PATH, err)`
  (validated by parsing, trailing tokens rejected).
  List bindings for repetition: `bind_list(name, value,
  err)` appends one item per call, `bind_list_as` is
  the typed form, and `bind_list_empty(name, err)`
  declares a zero-item list. (No per-kind bind methods:
  the CL36 impl-method cap is a hard budget.) Rebinding a scalar
  replaces it; scalar/list name reuse is an error.
- `render(out, err) -> bul` — quote! equivalent:
  expanded token text appended to `out`. Unfilled
  placeholder, list-as-scalar, mismatched repetition
  lengths, `+` on empty and `?` on many are positioned
  errors; unused bindings are allowed (upstream: unused
  variable) and counted by `unused_count()` after a
  render. Nested repetition is rejected (documented).
- Parse as a node kind (expand + parse, trailing tokens
  rejected, failure is a `SynError`, never a panic —
  upstream parse_quote! panics): `parse_expr/type/pat/
  path/generics/bound/stmt/block/lit/meta/attribute/
  use_tree/derive_input/file/item(err)`. `parse_item`
  requires exactly one item. Generic form:
  `syn_parse_quote_as(&q, selector, out, err) -> kind |
  count | -1` with `SYN_PARSE_AS_*` + `SYN_QUOTE_AS_*`
  selectors; `out` gets the canonical token-normalized
  print (item/file: expanded token text). One-call
  no-binding forms: `syn_parse_quote_expr/type/item`,
  `syn_parse_quote_spanned_expr` (Banglish
  `syn_quote_parse_koro_expr`, Bangla
  `সিন_কোট_পার্স_করো_এক্সপ্র`).
- Custom keyword: `syn_custom_keyword_new(name, err) ->
  SynCustomKeyword` (Banglish `syn_custom_keyword_notun`,
  Bangla `সিন_কাস্টম_কীওয়ার্ড_নতুন`) with `name(out)`,
  `display(out)` (`` `name` ``), `peek(&input)`,
  `peek2(&input)`, `parse(&bodlano input, err)`,
  `line()`/`col()` of the last parse,
  `to_tokens(out)`. Peek is exact ident equality (raw
  `r#name` matches), never a prefix; parse error is
  upstream's ``expected `name` ``.
- Custom punctuation: `syn_custom_punctuation_new(text,
  err) -> SynCustomPunctuation` (Banglish
  `syn_custom_punctuation_notun`, Bangla
  `সিন_কাস্টম_বিরাম_নতুন`) with `text(out)`,
  `display(out)`, `len()`, `peek`, `parse`,
  `line()`/`col()`, `to_tokens(out)`. Every non-final
  char must be Joint (byte-adjacent); spaced chars do
  not match, like upstream. A parse may consume part of
  a maximal-munch operator token (`%%` out of `%%=`),
  leaving the suffix pending on the cursor.
- Parse input cursor: `syn_parse_input_new(src, err) ->
  SynParseInput` (Banglish `syn_parse_input_notun`,
  Bangla `সিন_পার্স_ইনপুট_নতুন`) with `is_empty()`, `index()`, `line()` /
  `col()`, `peek_ident(name)` / `eat_ident(name)`,
  `peek_punct_text(text)` / `eat_punct_text(text)`,
  `bump()` (one token tree / pending punct char),
  `remaining(out)` (token-normalized).
- Standalone: `syn_custom_keyword_peek/parse(name, src,
  err)`, `syn_custom_punctuation_peek/parse(text, src,
  err)` (Banglish `..._dekho` for peek).

## Per-node hook registry (Step 12)

Upstream's 189 `visit_*` / 190 `visit_*_mut` / 191
`fold_*` overridable methods as a registry table
(`SynHooks`, free functions only — zero new impl
methods, CL36 budget untouched):

- Create: `syn_hooks_visit_new()` /
  `syn_hooks_visit_mut_new()` / `syn_hooks_fold_new()`
  (or `syn_hooks_new(mode)`, Banglish `syn_hooks_notun`,
  Bangla `সিন_হুক_নতুন`; modes `SYN_HOOKS_VISIT` /
  `SYN_HOOKS_VISIT_MUT` / `SYN_HOOKS_FOLD`).
- Register: `syn_hooks_on(&hooks, kind, cb)` by
  `SYN_VISIT_*` kind id (1..189), `SYN_HOOK_ATTRIBUTES`
  (190, mut/fold), `SYN_HOOK_VEC` (191, fold only), or
  `0` catch-all; `syn_hooks_on_name(&hooks, name, cb)`
  by upstream method name (`visit_expr_binary`,
  `visit_ident_mut`, `fold_lit_int`) or bare suffix
  (`expr_binary`). Re-registering a kind replaces it.
  `syn_hooks_off/has/count/clear/mode/fired/edits`.
  Name table: `syn_hook_method_name(mode, kind, out)`,
  `syn_hook_kind_from_name(name) -> kind | -1`
  (`lit_cstr`/`qself` spellings included).
- Callback: `kaj(ctx, index, kind) -> action` with
  `SYN_HOOK_KEEP/SKIP/REPLACE/REMOVE/STOP/ERROR`;
  ctx accessors `syn_hook_ctx_kind/depth/index/line/
  col/mode/name/text`, `syn_hook_ctx_replace(ctx, text)`
  before returning REPLACE. KEEP recurses (upstream
  default), SKIP does not descend (upstream override
  without the free `visit_*` call), STOP/ERROR are
  extensions.
- Visit: `syn_hooks_run_visit(&hooks, &visit, err)`,
  `syn_hooks_visit_file/expr` — hooks fire pre-order
  where upstream's per-node method would be entered.
- Visit-mut/fold: `syn_hooks_visit_mut_file/expr/pat/
  type/path/derive_input/meta` and
  `syn_hooks_fold_file/expr/pat/type/path/derive_input/
  meta` (Banglish `syn_hooks_fold_bodlao_expr`, Bangla
  `সিন_হুক_ফোল্ড_এক্সপ্র`). Two phases: node-kind hooks
  over the visit event stream (REPLACE/REMOVE collected
  as source-range edits, outermost wins; Attributes
  hook once per attribute list), then token-kind hooks
  (Ident/Lifetime/Lit kinds/TokenStream/doc
  MetaNameValue/punctuation via catch-all) in the token
  walk; result reprinted + reparsed, edits returned.
  Deviations: registry vs trait methods, source-range
  surgery vs AST substitution, node hooks before token
  hooks, Vec registrable but never fires, meta entry
  token-phase only, macro tokens walked.

## Step 14 additions (0.13.0)

- Canonical print: `syn_item_print(&item, out)`,
  `syn_file_print(&file, out)` (Banglish
  `syn_item_lekha_koro` / `syn_file_lekha_koro`, Bangla
  `সিন_আইটেম_লেখা_করো` / `সিন_ফাইল_লেখা_করো`) — every
  item kind from the structured AST, canonical spacing,
  roundtrip reparse-stable; node attrs (expr/pat/type/
  stmt/arm/field/input) print in place, inner attrs
  inside their body.
- Node attr accessors: `syn_expr_arm_attr_count/attr`,
  `syn_expr_field_attr_count/attr`,
  `syn_pat_field_attr_count/attr`,
  `syn_item_input_attr_count/attr`,
  `syn_item_inner_attr_count/attr` — structured
  `SynMeta` records like items.
- Clone/eq/hash/Debug, free functions per handle
  (`file/item/type/path/generics/bound/expr/pat/stmt/
  block/lit/use_tree/derive_input/meta/attribute/
  token_stream`): `syn_<h>_clone(&v)`,
  `syn_<h>_eq(&a, &b)` (span-insensitive),
  `syn_<h>_eq_spans(&a, &b)`, `syn_<h>_hash(&v)`
  (FNV-1a 32 over the Debug dump; eq implies equal
  hash), `syn_<h>_debug(&v, out)`. Clone is print +
  reparse: deep and independent, spans reset
  (upstream clone preserves spans).
- Float: `parse_f64` is correctly rounded (exact
  rational conversion, subnormals, halfway-to-even;
  overflow is infinity). `syn_lit_parse_f64_bits(&lit,
  err)` and `syn_lit_parse_f32_bits(&lit, err)` return
  the `base10_parse::<f64/f32>` bit patterns (no f32
  handle type exists in the language surface).
- XID: `syn_is_xid_start(cp)`,
  `syn_is_xid_continue(cp)`, `syn_ident_is_valid(src)`
  (Banglish `syn_ident_valid_kina`) over embedded
  Unicode 16.0 XID tables (684 XID_Start / 800 XID_Continue ranges); the lexer validates
  identifiers, lifetimes, raw idents and literal
  suffixes against them and rejects invalid UTF-8.

## Per-function reference (complete)

Coverage: **1348/1348** public entry points listed
below (326 free `syn_*` functions, 37 Bangla
functions, 475 impl methods, 486 constants,
24 handle types), extracted from `src/lib.prr`
signatures at 0.13.0. Banglish aliases are `syn_*`
free functions and are listed with the rest.

### Handle types

`TokenStream`, `SynFile`, `SynItem`, `SynError`, `SynType`, `SynPath`, `SynGenerics`, `SynBound`, `SynExpr`, `SynPat`, `SynStmt`, `SynBlock`, `SynLit`, `SynUseTree`, `SynDeriveInput`, `SynMeta`, `SynAttribute`, `SynQuote`, `SynCustomKeyword`, `SynCustomPunctuation`, `SynParseInput`, `SynVisit`, `SynMetaIter`, `SynHooks`

### Free functions (326)

- `syn_tokenize(src: &lekha, err: &bodlano SynError) -> TokenStream`
- `syn_token_koro(src: &lekha, err: &bodlano SynError) -> TokenStream`
- `syn_error_notun() -> SynError`
- `syn_bhul_notun() -> SynError`
- `syn_parse_file(src: &lekha, err: &bodlano SynError) -> SynFile`
- `syn_file_parse_koro(src: &lekha, err: &bodlano SynError) -> SynFile`
- `syn_item_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_parse_type(src: &lekha, err: &bodlano SynError) -> SynType`
- `syn_type_parse_koro(src: &lekha, err: &bodlano SynError) -> SynType`
- `syn_parse_path(src: &lekha, err: &bodlano SynError) -> SynPath`
- `syn_path_parse_koro(src: &lekha, err: &bodlano SynError) -> SynPath`
- `syn_parse_generics(src: &lekha, err: &bodlano SynError) -> SynGenerics`
- `syn_generics_parse_koro(src: &lekha, err: &bodlano SynError) -> SynGenerics`
- `syn_parse_bound(src: &lekha, err: &bodlano SynError) -> SynBound`
- `syn_bound_parse_koro(src: &lekha, err: &bodlano SynError) -> SynBound`
- `syn_type_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_parse_expr(src: &lekha, err: &bodlano SynError) -> SynExpr`
- `syn_expr_parse_koro(src: &lekha, err: &bodlano SynError) -> SynExpr`
- `syn_parse_pat(src: &lekha, err: &bodlano SynError) -> SynPat`
- `syn_pat_parse_koro(src: &lekha, err: &bodlano SynError) -> SynPat`
- `syn_parse_stmt(src: &lekha, err: &bodlano SynError) -> SynStmt`
- `syn_stmt_parse_koro(src: &lekha, err: &bodlano SynError) -> SynStmt`
- `syn_parse_block(src: &lekha, err: &bodlano SynError) -> SynBlock`
- `syn_block_parse_koro(src: &lekha, err: &bodlano SynError) -> SynBlock`
- `syn_expr_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_pat_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_parse_lit(src: &lekha, err: &bodlano SynError) -> SynLit`
- `syn_lit_parse_koro(src: &lekha, err: &bodlano SynError) -> SynLit`
- `syn_lit_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_lit_str_new(value: &lekha) -> SynLit`
- `syn_lit_byte_str_new(value: &nijlekha) -> SynLit`
- `syn_lit_c_str_new(value: &lekha, err: &bodlano SynError) -> SynLit`
- `syn_lit_char_new(cp: songkhya, err: &bodlano SynError) -> SynLit`
- `syn_lit_byte_new(b: songkhya, err: &bodlano SynError) -> SynLit`
- `syn_lit_bool_new(value: bul) -> SynLit`
- `syn_lit_int_new(repr: &lekha, err: &bodlano SynError) -> SynLit`
- `syn_lit_float_new(repr: &lekha, err: &bodlano SynError) -> SynLit`
- `syn_parse_use_tree(src: &lekha, err: &bodlano SynError) -> SynUseTree`
- `syn_use_tree_parse_koro(src: &lekha, err: &bodlano SynError) -> SynUseTree`
- `syn_use_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_parse_derive_input(src: &lekha, err: &bodlano SynError) -> SynDeriveInput`
- `syn_derive_input_parse_koro(src: &lekha, err: &bodlano SynError) -> SynDeriveInput`
- `syn_data_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_fields_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_visit_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_visit_dhoron_nam(kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_visit_file(file: &SynFile) -> SynVisit`
- `syn_visit_item(item: &SynItem) -> SynVisit`
- `syn_visit_expr(expr: &SynExpr) -> SynVisit`
- `syn_visit_pat(pat: &SynPat) -> SynVisit`
- `syn_visit_type(ty: &SynType) -> SynVisit`
- `syn_visit_path(path: &SynPath) -> SynVisit`
- `syn_visit_generics(generics: &SynGenerics) -> SynVisit`
- `syn_visit_bound(bound: &SynBound) -> SynVisit`
- `syn_visit_stmt(stmt: &SynStmt) -> SynVisit`
- `syn_visit_block(block: &SynBlock) -> SynVisit`
- `syn_visit_use_tree(tree: &SynUseTree) -> SynVisit`
- `syn_visit_derive_input(input: &SynDeriveInput) -> SynVisit`
- `syn_visit_lit(lit: &SynLit) -> SynVisit`
- `syn_file_visit_koro(file: &SynFile) -> SynVisit`
- `syn_item_visit_koro(item: &SynItem) -> SynVisit`
- `syn_expr_visit_koro(expr: &SynExpr) -> SynVisit`
- `syn_pat_visit_koro(pat: &SynPat) -> SynVisit`
- `syn_type_visit_koro(ty: &SynType) -> SynVisit`
- `syn_path_visit_koro(path: &SynPath) -> SynVisit`
- `syn_generics_visit_koro(generics: &SynGenerics) -> SynVisit`
- `syn_bound_visit_koro(bound: &SynBound) -> SynVisit`
- `syn_stmt_visit_koro(stmt: &SynStmt) -> SynVisit`
- `syn_block_visit_koro(block: &SynBlock) -> SynVisit`
- `syn_use_tree_visit_koro(tree: &SynUseTree) -> SynVisit`
- `syn_derive_input_visit_koro(input: &SynDeriveInput) -> SynVisit`
- `syn_lit_visit_koro(lit: &SynLit) -> SynVisit`
- `syn_fold_rename_ident_file(file: &SynFile, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_expr(expr: &SynExpr, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_pat(pat: &SynPat, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_type(ty: &SynType, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_path(path: &SynPath, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_derive_input(input: &SynDeriveInput, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_replace_lit_expr(expr: &SynExpr, old_repr: &lekha, new_repr: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_file(file: &SynFile, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_expr(expr: &SynExpr, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_pat(pat: &SynPat, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_type(ty: &SynType, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_path(path: &SynPath, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_nam_bodlao_derive_input(input: &SynDeriveInput, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_lit_bodlao_expr(expr: &SynExpr, old_repr: &lekha, new_repr: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_parse_meta(src: &lekha, err: &bodlano SynError) -> SynMeta`
- `syn_meta_parse_koro(src: &lekha, err: &bodlano SynError) -> SynMeta`
- `syn_parse_attribute(src: &lekha, err: &bodlano SynError) -> SynAttribute`
- `syn_attribute_parse_koro(src: &lekha, err: &bodlano SynError) -> SynAttribute`
- `syn_meta_parse_args(meta: &SynMeta, selector: songkhya, err: &bodlano SynError) -> songkhya`
- `syn_lit_parse_expr(lit: &SynLit, err: &bodlano SynError) -> SynExpr`
- `syn_lit_parse_type(lit: &SynLit, err: &bodlano SynError) -> SynType`
- `syn_lit_parse_path(lit: &SynLit, err: &bodlano SynError) -> SynPath`
- `syn_lit_parse_meta(lit: &SynLit, err: &bodlano SynError) -> SynMeta`
- `syn_lit_parse_as(lit: &SynLit, selector: songkhya, err: &bodlano SynError) -> songkhya`
- `syn_lit_parse_koro_expr(lit: &SynLit, err: &bodlano SynError) -> SynExpr`
- `syn_file_has_frontmatter(file: &SynFile) -> bul`
- `syn_file_frontmatter_text(file: &SynFile, out: &bodlano nijlekha) -> bul`
- `syn_file_frontmatter_ache(file: &SynFile) -> bul`
- `syn_item_is_macro_declarative(item: &SynItem) -> bul`
- `syn_item_macro_name(item: &SynItem, out: &bodlano nijlekha) -> bul`
- `syn_item_macro_params(item: &SynItem, out: &bodlano nijlekha) -> bul`
- `syn_item_macro_body(item: &SynItem, out: &bodlano nijlekha) -> bul`
- `syn_item_macro_params_delim(item: &SynItem) -> songkhya`
- `syn_visit_ctx_kind(ctx: songkhya) -> songkhya`
- `syn_visit_ctx_depth(ctx: songkhya) -> songkhya`
- `syn_visit_ctx_index(ctx: songkhya) -> songkhya`
- `syn_visit_ctx_line(ctx: songkhya) -> songkhya`
- `syn_visit_ctx_col(ctx: songkhya) -> songkhya`
- `syn_visit_ctx_name(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_visit_ctx_text(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_visit_each(visit: &SynVisit, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> songkhya`
- `syn_visit_prune(visit: &SynVisit, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> SynVisit`
- `syn_visit_protteke(visit: &SynVisit, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> songkhya`
- `syn_visit_chhantai_koro(visit: &SynVisit, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> SynVisit`
- `syn_mut_ctx_kind(ctx: songkhya) -> songkhya`
- `syn_mut_ctx_depth(ctx: songkhya) -> songkhya`
- `syn_mut_ctx_occurrence(ctx: songkhya) -> songkhya`
- `syn_mut_ctx_token_kind(ctx: songkhya) -> songkhya`
- `syn_mut_ctx_delimiter(ctx: songkhya) -> songkhya`
- `syn_mut_ctx_text(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_mut_ctx_replace(ctx: songkhya, replacement: &lekha) -> bul`
- `syn_fold_ctx_kind(ctx: songkhya) -> songkhya`
- `syn_fold_ctx_depth(ctx: songkhya) -> songkhya`
- `syn_fold_ctx_occurrence(ctx: songkhya) -> songkhya`
- `syn_fold_ctx_text(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_fold_ctx_replace(ctx: songkhya, replacement: &lekha) -> bul`
- `syn_visit_mut_file(file: &SynFile, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_expr(expr: &SynExpr, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_pat(pat: &SynPat, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_type(ty: &SynType, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_path(path: &SynPath, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_derive_input(input: &SynDeriveInput, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_meta(meta: &SynMeta, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_file(file: &SynFile, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_expr(expr: &SynExpr, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_pat(pat: &SynPat, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_type(ty: &SynType, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_path(path: &SynPath, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_derive_input(input: &SynDeriveInput, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_meta(meta: &SynMeta, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_visit_mut_bodlao_expr(expr: &SynExpr, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_hook_bodlao_expr(expr: &SynExpr, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_lifetime_type(ty: &SynType, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_lifetime_expr(expr: &SynExpr, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_lifetime_file(file: &SynFile, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_fold_rename_ident_meta(meta: &SynMeta, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_meta_iter(meta: &SynMeta, err: &bodlano SynError) -> SynMetaIter`
- `syn_meta_iter_koro(meta: &SynMeta, err: &bodlano SynError) -> SynMetaIter`
- `syn_meta_ctx_index(ctx: songkhya) -> songkhya`
- `syn_meta_ctx_kind(ctx: songkhya) -> songkhya`
- `syn_meta_ctx_meta(ctx: songkhya) -> SynMeta`
- `syn_meta_ctx_path(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_meta_parse_nested(meta: &SynMeta, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, err: &bodlano SynError) -> songkhya`
- `syn_meta_nested_parse_koro(meta: &SynMeta, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, err: &bodlano SynError) -> songkhya`
- `syn_quote_new(template: &lekha, err: &bodlano SynError) -> SynQuote`
- `syn_quote_notun(template: &lekha, err: &bodlano SynError) -> SynQuote`
- `syn_quote_spanned_new(template: &lekha, line: songkhya, col: songkhya, err: &bodlano SynError) -> SynQuote`
- `syn_quote_spanned_notun(template: &lekha, line: songkhya, col: songkhya, err: &bodlano SynError) -> SynQuote`
- `syn_parse_quote_expr(template: &lekha, err: &bodlano SynError) -> SynExpr`
- `syn_parse_quote_type(template: &lekha, err: &bodlano SynError) -> SynType`
- `syn_parse_quote_item(template: &lekha, err: &bodlano SynError) -> SynItem`
- `syn_parse_quote_spanned_expr(template: &lekha, line: songkhya, col: songkhya, err: &bodlano SynError) -> SynExpr`
- `syn_quote_parse_koro_expr(template: &lekha, err: &bodlano SynError) -> SynExpr`
- `syn_parse_quote_as(q: &SynQuote, selector: songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_quote_parse_as_koro(q: &SynQuote, selector: songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_custom_keyword_new(name: &lekha, err: &bodlano SynError) -> SynCustomKeyword`
- `syn_custom_keyword_notun(name: &lekha, err: &bodlano SynError) -> SynCustomKeyword`
- `syn_custom_punctuation_new(text: &lekha, err: &bodlano SynError) -> SynCustomPunctuation`
- `syn_custom_punctuation_notun(text: &lekha, err: &bodlano SynError) -> SynCustomPunctuation`
- `syn_parse_input_new(src: &lekha, err: &bodlano SynError) -> SynParseInput`
- `syn_parse_input_notun(src: &lekha, err: &bodlano SynError) -> SynParseInput`
- `syn_custom_keyword_peek(name: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_custom_keyword_parse(name: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_custom_punctuation_peek(text: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_custom_punctuation_parse(text: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_custom_keyword_dekho(name: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_custom_punctuation_dekho(text: &lekha, src: &lekha, err: &bodlano SynError) -> bul`
- `syn_hooks_new(mode: songkhya) -> SynHooks`
- `syn_hooks_visit_new() -> SynHooks`
- `syn_hooks_visit_mut_new() -> SynHooks`
- `syn_hooks_fold_new() -> SynHooks`
- `syn_hooks_notun(mode: songkhya) -> SynHooks`
- `syn_hooks_mode(hooks: &SynHooks) -> songkhya`
- `syn_hooks_count(hooks: &SynHooks) -> songkhya`
- `syn_hooks_fired(hooks: &SynHooks) -> songkhya`
- `syn_hooks_edits(hooks: &SynHooks) -> songkhya`
- `syn_hooks_has(hooks: &SynHooks, kind: songkhya) -> bul`
- `syn_hooks_on(hooks: &SynHooks, kind: songkhya, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> bul`
- `syn_hooks_off(hooks: &SynHooks, kind: songkhya) -> bul`
- `syn_hooks_clear(hooks: &SynHooks) -> songkhya`
- `syn_hooks_bosao(hooks: &SynHooks, kind: songkhya, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> bul`
- `syn_hook_method_name(mode: songkhya, kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_hooks_method_name(hooks: &SynHooks, kind: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_hook_kind_from_name(name: &lekha) -> songkhya`
- `syn_hooks_on_name(hooks: &SynHooks, name: &lekha, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> bul`
- `syn_hooks_nam_bosao(hooks: &SynHooks, name: &lekha, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> bul`
- `syn_hook_ctx_kind(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_depth(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_index(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_line(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_col(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_mode(ctx: songkhya) -> songkhya`
- `syn_hook_ctx_name(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_hook_ctx_text(ctx: songkhya, out: &bodlano nijlekha) -> bul`
- `syn_hook_ctx_replace(ctx: songkhya, replacement: &lekha) -> bul`
- `syn_hooks_run_visit(hooks: &SynHooks, visit: &SynVisit, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_file(hooks: &SynHooks, file: &SynFile, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_expr(hooks: &SynHooks, expr: &SynExpr, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_chalao(hooks: &SynHooks, visit: &SynVisit, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_file(hooks: &SynHooks, file: &SynFile, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_expr(hooks: &SynHooks, expr: &SynExpr, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_pat(hooks: &SynHooks, pat: &SynPat, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_type(hooks: &SynHooks, ty: &SynType, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_path(hooks: &SynHooks, path: &SynPath, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_derive_input(hooks: &SynHooks, input: &SynDeriveInput, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_visit_mut_meta(hooks: &SynHooks, meta: &SynMeta, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_file(hooks: &SynHooks, file: &SynFile, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_expr(hooks: &SynHooks, expr: &SynExpr, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_pat(hooks: &SynHooks, pat: &SynPat, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_type(hooks: &SynHooks, ty: &SynType, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_path(hooks: &SynHooks, path: &SynPath, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_derive_input(hooks: &SynHooks, input: &SynDeriveInput, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_meta(hooks: &SynHooks, meta: &SynMeta, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_hooks_fold_bodlao_expr(hooks: &SynHooks, expr: &SynExpr, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `syn_item_print(item: &SynItem, out: &bodlano nijlekha) -> songkhya`
- `syn_item_lekha_koro(item: &SynItem, out: &bodlano nijlekha) -> songkhya`
- `syn_file_print(file: &SynFile, out: &bodlano nijlekha) -> songkhya`
- `syn_file_lekha_koro(file: &SynFile, out: &bodlano nijlekha) -> songkhya`
- `syn_expr_arm_attr_count(expr: &SynExpr, arm: songkhya) -> songkhya`
- `syn_expr_arm_attr(expr: &SynExpr, arm: songkhya, i: songkhya) -> SynMeta`
- `syn_expr_field_attr_count(expr: &SynExpr, field: songkhya) -> songkhya`
- `syn_expr_field_attr(expr: &SynExpr, field: songkhya, i: songkhya) -> SynMeta`
- `syn_pat_field_attr_count(pat: &SynPat, field: songkhya) -> songkhya`
- `syn_pat_field_attr(pat: &SynPat, field: songkhya, i: songkhya) -> SynMeta`
- `syn_item_input_attr_count(item: &SynItem, input: songkhya) -> songkhya`
- `syn_item_input_attr(item: &SynItem, input: songkhya, i: songkhya) -> SynMeta`
- `syn_item_inner_attr_count(item: &SynItem) -> songkhya`
- `syn_item_inner_attr(item: &SynItem, want: songkhya) -> SynMeta`
- `syn_is_xid_start(cp: songkhya) -> bul`
- `syn_is_xid_continue(cp: songkhya) -> bul`
- `syn_ident_is_valid(src: &lekha) -> bul`
- `syn_ident_valid_kina(src: &lekha) -> bul`
- `syn_lit_parse_f64_bits(lit: &SynLit, err: &bodlano SynError) -> songkhya`
- `syn_lit_parse_f32_bits(lit: &SynLit, err: &bodlano SynError) -> songkhya`
- `syn_file_clone(v: &SynFile) -> SynFile`
- `syn_file_eq(a: &SynFile, b: &SynFile) -> bul`
- `syn_file_eq_spans(a: &SynFile, b: &SynFile) -> bul`
- `syn_file_hash(v: &SynFile) -> songkhya`
- `syn_file_debug(v: &SynFile, out: &bodlano nijlekha) -> songkhya`
- `syn_item_clone(v: &SynItem) -> SynItem`
- `syn_item_eq(a: &SynItem, b: &SynItem) -> bul`
- `syn_item_eq_spans(a: &SynItem, b: &SynItem) -> bul`
- `syn_item_hash(v: &SynItem) -> songkhya`
- `syn_item_debug(v: &SynItem, out: &bodlano nijlekha) -> songkhya`
- `syn_type_clone(v: &SynType) -> SynType`
- `syn_type_eq(a: &SynType, b: &SynType) -> bul`
- `syn_type_eq_spans(a: &SynType, b: &SynType) -> bul`
- `syn_type_hash(v: &SynType) -> songkhya`
- `syn_type_debug(v: &SynType, out: &bodlano nijlekha) -> songkhya`
- `syn_path_clone(v: &SynPath) -> SynPath`
- `syn_path_eq(a: &SynPath, b: &SynPath) -> bul`
- `syn_path_eq_spans(a: &SynPath, b: &SynPath) -> bul`
- `syn_path_hash(v: &SynPath) -> songkhya`
- `syn_path_debug(v: &SynPath, out: &bodlano nijlekha) -> songkhya`
- `syn_generics_clone(v: &SynGenerics) -> SynGenerics`
- `syn_generics_eq(a: &SynGenerics, b: &SynGenerics) -> bul`
- `syn_generics_eq_spans(a: &SynGenerics, b: &SynGenerics) -> bul`
- `syn_generics_hash(v: &SynGenerics) -> songkhya`
- `syn_generics_debug(v: &SynGenerics, out: &bodlano nijlekha) -> songkhya`
- `syn_bound_clone(v: &SynBound) -> SynBound`
- `syn_bound_eq(a: &SynBound, b: &SynBound) -> bul`
- `syn_bound_eq_spans(a: &SynBound, b: &SynBound) -> bul`
- `syn_bound_hash(v: &SynBound) -> songkhya`
- `syn_bound_debug(v: &SynBound, out: &bodlano nijlekha) -> songkhya`
- `syn_expr_clone(v: &SynExpr) -> SynExpr`
- `syn_expr_eq(a: &SynExpr, b: &SynExpr) -> bul`
- `syn_expr_eq_spans(a: &SynExpr, b: &SynExpr) -> bul`
- `syn_expr_hash(v: &SynExpr) -> songkhya`
- `syn_expr_debug(v: &SynExpr, out: &bodlano nijlekha) -> songkhya`
- `syn_pat_clone(v: &SynPat) -> SynPat`
- `syn_pat_eq(a: &SynPat, b: &SynPat) -> bul`
- `syn_pat_eq_spans(a: &SynPat, b: &SynPat) -> bul`
- `syn_pat_hash(v: &SynPat) -> songkhya`
- `syn_pat_debug(v: &SynPat, out: &bodlano nijlekha) -> songkhya`
- `syn_stmt_clone(v: &SynStmt) -> SynStmt`
- `syn_stmt_eq(a: &SynStmt, b: &SynStmt) -> bul`
- `syn_stmt_eq_spans(a: &SynStmt, b: &SynStmt) -> bul`
- `syn_stmt_hash(v: &SynStmt) -> songkhya`
- `syn_stmt_debug(v: &SynStmt, out: &bodlano nijlekha) -> songkhya`
- `syn_block_clone(v: &SynBlock) -> SynBlock`
- `syn_block_eq(a: &SynBlock, b: &SynBlock) -> bul`
- `syn_block_eq_spans(a: &SynBlock, b: &SynBlock) -> bul`
- `syn_block_hash(v: &SynBlock) -> songkhya`
- `syn_block_debug(v: &SynBlock, out: &bodlano nijlekha) -> songkhya`
- `syn_lit_clone(v: &SynLit) -> SynLit`
- `syn_lit_eq(a: &SynLit, b: &SynLit) -> bul`
- `syn_lit_eq_spans(a: &SynLit, b: &SynLit) -> bul`
- `syn_lit_hash(v: &SynLit) -> songkhya`
- `syn_lit_debug(v: &SynLit, out: &bodlano nijlekha) -> songkhya`
- `syn_use_tree_clone(v: &SynUseTree) -> SynUseTree`
- `syn_use_tree_eq(a: &SynUseTree, b: &SynUseTree) -> bul`
- `syn_use_tree_eq_spans(a: &SynUseTree, b: &SynUseTree) -> bul`
- `syn_use_tree_hash(v: &SynUseTree) -> songkhya`
- `syn_use_tree_debug(v: &SynUseTree, out: &bodlano nijlekha) -> songkhya`
- `syn_derive_input_clone(v: &SynDeriveInput) -> SynDeriveInput`
- `syn_derive_input_eq(a: &SynDeriveInput, b: &SynDeriveInput) -> bul`
- `syn_derive_input_eq_spans(a: &SynDeriveInput, b: &SynDeriveInput) -> bul`
- `syn_derive_input_hash(v: &SynDeriveInput) -> songkhya`
- `syn_derive_input_debug(v: &SynDeriveInput, out: &bodlano nijlekha) -> songkhya`
- `syn_meta_clone(v: &SynMeta) -> SynMeta`
- `syn_meta_eq(a: &SynMeta, b: &SynMeta) -> bul`
- `syn_meta_eq_spans(a: &SynMeta, b: &SynMeta) -> bul`
- `syn_meta_hash(v: &SynMeta) -> songkhya`
- `syn_meta_debug(v: &SynMeta, out: &bodlano nijlekha) -> songkhya`
- `syn_attribute_clone(v: &SynAttribute) -> SynAttribute`
- `syn_attribute_eq(a: &SynAttribute, b: &SynAttribute) -> bul`
- `syn_attribute_eq_spans(a: &SynAttribute, b: &SynAttribute) -> bul`
- `syn_attribute_hash(v: &SynAttribute) -> songkhya`
- `syn_attribute_debug(v: &SynAttribute, out: &bodlano nijlekha) -> songkhya`
- `syn_token_stream_clone(v: &TokenStream) -> TokenStream`
- `syn_token_stream_eq(a: &TokenStream, b: &TokenStream) -> bul`
- `syn_token_stream_eq_spans(a: &TokenStream, b: &TokenStream) -> bul`
- `syn_token_stream_hash(v: &TokenStream) -> songkhya`
- `syn_token_stream_debug(v: &TokenStream, out: &bodlano nijlekha) -> songkhya`

### Bangla functions (37)

- `সিন_টোকেন_করো(src: &lekha, err: &bodlano SynError) -> TokenStream`
- `সিন_ফাইল_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynFile`
- `সিন_টাইপ_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynType`
- `সিন_পথ_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynPath`
- `সিন_জেনেরিক্স_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynGenerics`
- `সিন_এক্সপ্র_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynExpr`
- `সিন_প্যাটার্ন_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynPat`
- `সিন_স্টেটমেন্ট_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynStmt`
- `সিন_ব্লক_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynBlock`
- `সিন_আক্ষরিক_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynLit`
- `সিন_ব্যবহার_গাছ_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynUseTree`
- `সিন_ডেরাইভ_ইনপুট_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynDeriveInput`
- `সিন_ফাইল_ভিজিট_করো(file: &SynFile) -> SynVisit`
- `সিন_এক্সপ্র_ভিজিট_করো(expr: &SynExpr) -> SynVisit`
- `সিন_আইটেম_ভিজিট_করো(item: &SynItem) -> SynVisit`
- `সিন_প্যাট_ভিজিট_করো(pat: &SynPat) -> SynVisit`
- `সিন_টাইপ_ভিজিট_করো(ty: &SynType) -> SynVisit`
- `সিন_পাথ_ভিজিট_করো(path: &SynPath) -> SynVisit`
- `সিন_ফোল্ড_নাম_বদলাও_এক্সপ্র(expr: &SynExpr, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `সিন_ফোল্ড_নাম_বদলাও_ফাইল(file: &SynFile, old: &lekha, new: &lekha, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `সিন_মেটা_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynMeta`
- `সিন_অ্যাট্রিবিউট_পার্স_করো(src: &lekha, err: &bodlano SynError) -> SynAttribute`
- `সিন_লিট_পার্স_করো_এক্সপ্র(lit: &SynLit, err: &bodlano SynError) -> SynExpr`
- `সিন_ফাইল_ফ্রন্টম্যাটার_আছে(file: &SynFile) -> bul`
- `সিন_ভিজিট_মিউট_এক্সপ্র(expr: &SynExpr, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `সিন_মেটা_নেস্টেড_পার্স_করো(meta: &SynMeta, cb: kaj(songkhya, songkhya, songkhya) -> songkhya, err: &bodlano SynError) -> songkhya`
- `সিন_কোট_নতুন(template: &lekha, err: &bodlano SynError) -> SynQuote`
- `সিন_কোট_পার্স_করো_এক্সপ্র(template: &lekha, err: &bodlano SynError) -> SynExpr`
- `সিন_কাস্টম_কীওয়ার্ড_নতুন(name: &lekha, err: &bodlano SynError) -> SynCustomKeyword`
- `সিন_কাস্টম_বিরাম_নতুন(text: &lekha, err: &bodlano SynError) -> SynCustomPunctuation`
- `সিন_পার্স_ইনপুট_নতুন(src: &lekha, err: &bodlano SynError) -> SynParseInput`
- `সিন_হুক_নতুন(mode: songkhya) -> SynHooks`
- `সিন_হুক_বসাও(hooks: &SynHooks, kind: songkhya, cb: kaj(songkhya, songkhya, songkhya) -> songkhya) -> bul`
- `সিন_হুক_ভিজিট_চালাও(hooks: &SynHooks, visit: &SynVisit, err: &bodlano SynError) -> songkhya`
- `সিন_হুক_ফোল্ড_এক্সপ্র(hooks: &SynHooks, expr: &SynExpr, out: &bodlano nijlekha, err: &bodlano SynError) -> songkhya`
- `সিন_আইটেম_লেখা_করো(item: &SynItem, out: &bodlano nijlekha) -> songkhya`
- `সিন_ফাইল_লেখা_করো(file: &SynFile, out: &bodlano nijlekha) -> songkhya`

### Impl methods (475)

#### TokenStream (17)

- `len(&ami) -> songkhya`
- `doirgho(&ami) -> songkhya`
- `is_empty(&ami) -> bul`
- `token_kind(&ami, i: songkhya) -> songkhya`
- `token_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `token_extra(&ami, i: songkhya) -> songkhya`
- `token_start_byte(&ami, i: songkhya) -> songkhya`
- `token_end_byte(&ami, i: songkhya) -> songkhya`
- `token_line(&ami, i: songkhya) -> songkhya`
- `token_col(&ami, i: songkhya) -> songkhya`
- `token_end_line(&ami, i: songkhya) -> songkhya`
- `token_end_col(&ami, i: songkhya) -> songkhya`
- `group_stream(&ami, i: songkhya) -> TokenStream`
- `dol_stream(&ami, i: songkhya) -> TokenStream`
- `token_lit(&ami, i: songkhya) -> SynLit`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`

#### SynFile (11)

- `item_count(&ami) -> songkhya`
- `item_sonkha(&ami) -> songkhya`
- `item(&ami, i: songkhya) -> SynItem`
- `shebang(&ami, out: &bodlano nijlekha) -> bul`
- `attr_count(&ami) -> songkhya`
- `attr_path(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_tokens(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_meta(&ami, i: songkhya) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `attr_inner(&ami, i: songkhya) -> bul`

#### SynItem (74)

- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `nam(&ami, out: &bodlano nijlekha) -> bul`
- `vis(&ami) -> songkhya`
- `vis_text(&ami, out: &bodlano nijlekha) -> bul`
- `detail(&ami, out: &bodlano nijlekha) -> bul`
- `extra(&ami, out: &bodlano nijlekha) -> bul`
- `generics(&ami, out: &bodlano nijlekha) -> bul`
- `where_clause(&ami, out: &bodlano nijlekha) -> bul`
- `flags(&ami) -> songkhya`
- `count1(&ami) -> songkhya`
- `count2(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `start_byte(&ami) -> songkhya`
- `end_byte(&ami) -> songkhya`
- `attr_count(&ami) -> songkhya`
- `attr_path(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_tokens(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_meta(&ami, i: songkhya) -> songkhya`
- `member_count(&ami) -> songkhya`
- `sodossho_sonkha(&ami) -> songkhya`
- `member_kind(&ami, i: songkhya) -> songkhya`
- `member_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `member_type(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `member_vis(&ami, i: songkhya) -> songkhya`
- `member_extra(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `use_tree(&ami) -> SynUseTree`
- `use_leading_colon(&ami) -> bul`
- `generics_node(&ami) -> SynGenerics`
- `where_node(&ami) -> SynGenerics`
- `type_node(&ami) -> SynType`
- `trait_type_node(&ami) -> SynType`
- `bound_count(&ami) -> songkhya`
- `bound_kind(&ami, i: songkhya) -> songkhya`
- `bound_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `bound_path(&ami, i: songkhya) -> SynPath`
- `input_count(&ami) -> songkhya`
- `input_kind(&ami, i: songkhya) -> songkhya`
- `input_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `input_type(&ami, i: songkhya) -> SynType`
- `input_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `member_type_node(&ami, i: songkhya) -> SynType`
- `member_generics(&ami, i: songkhya) -> SynGenerics`
- `member_where(&ami, i: songkhya) -> SynGenerics`
- `member_bound_count(&ami, i: songkhya) -> songkhya`
- `member_bound_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `member_input_count(&ami, i: songkhya) -> songkhya`
- `member_input_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_count(&ami, i: songkhya) -> songkhya`
- `variant_field_name(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_type(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_type_node(&ami, i: songkhya, j: songkhya) -> SynType`
- `body_block(&ami) -> SynBlock`
- `expr_node(&ami) -> SynExpr`
- `input_pat(&ami, i: songkhya) -> SynPat`
- `member_expr_node(&ami, i: songkhya) -> SynExpr`
- `member_body_block(&ami, i: songkhya) -> SynBlock`
- `member_vis_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `member_attr_count(&ami, i: songkhya) -> songkhya`
- `member_attr_path(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `member_attr_tokens(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `member_attr_meta(&ami, i: songkhya, j: songkhya) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `attr_inner(&ami, i: songkhya) -> bul`
- `member_attr(&ami, i: songkhya, j: songkhya) -> SynMeta`
- `variant_fields_kind(&ami, i: songkhya) -> songkhya`
- `variant_field_vis(&ami, i: songkhya, j: songkhya) -> songkhya`
- `variant_field_vis_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `derive_input(&ami) -> SynDeriveInput`
- `inner_count(&ami) -> songkhya`
- `inner_item(&ami, i: songkhya) -> SynItem`

#### SynError (7)

- `is_ok(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `byte(&ami) -> songkhya`
- `message(&ami, out: &bodlano nijlekha) -> bul`
- `barta(&ami, out: &bodlano nijlekha) -> bul`

#### SynType (27)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `flags(&ami) -> songkhya`
- `attr_count(&ami) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `elem(&ami) -> SynType`
- `path(&ami) -> SynPath`
- `lifetime(&ami, out: &bodlano nijlekha) -> bul`
- `text(&ami, out: &bodlano nijlekha) -> bul`
- `macro_tokens(&ami, out: &bodlano nijlekha) -> bul`
- `bound_count(&ami) -> songkhya`
- `bound_kind(&ami, i: songkhya) -> songkhya`
- `bound_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `bound_path(&ami, i: songkhya) -> SynPath`
- `elem_count(&ami) -> songkhya`
- `elem_at(&ami, i: songkhya) -> SynType`
- `input_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `output(&ami) -> SynType`
- `len_expr(&ami) -> SynExpr`
- `qself_type(&ami) -> SynType`
- `qself_position(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`

#### SynPath (19)

- `is_empty(&ami) -> bul`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `leading_colon(&ami) -> bul`
- `segment_count(&ami) -> songkhya`
- `segment_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `segment_args_kind(&ami, i: songkhya) -> songkhya`
- `segment_turbofish(&ami, i: songkhya) -> bul`
- `arg_count(&ami, i: songkhya) -> songkhya`
- `arg_kind(&ami, i: songkhya, j: songkhya) -> songkhya`
- `arg_name(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `arg_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `arg_type(&ami, i: songkhya, j: songkhya) -> SynType`
- `arg_expr(&ami, i: songkhya, j: songkhya) -> SynExpr`
- `arg_bound_count(&ami, i: songkhya, j: songkhya) -> songkhya`
- `arg_bound_text(&ami, i: songkhya, j: songkhya, k: songkhya, out: &bodlano nijlekha) -> bul`
- `output(&ami, i: songkhya) -> SynType`
- `get_ident(&ami, out: &bodlano nijlekha) -> bul`
- `is_ident(&ami, name: &lekha) -> bul`

#### SynGenerics (22)

- `is_empty(&ami) -> bul`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `param_count(&ami) -> songkhya`
- `param_kind(&ami, i: songkhya) -> songkhya`
- `param_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `param_attr_count(&ami, i: songkhya) -> songkhya`
- `param_attr(&ami, i: songkhya, j: songkhya) -> SynMeta`
- `param_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `param_bound_count(&ami, i: songkhya) -> songkhya`
- `param_bound_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `param_default_type(&ami, i: songkhya) -> SynType`
- `param_type(&ami, i: songkhya) -> SynType`
- `param_default_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `param_default_expr(&ami, i: songkhya) -> SynExpr`
- `where_node(&ami) -> SynGenerics`
- `where_count(&ami) -> songkhya`
- `predicate_kind(&ami, i: songkhya) -> songkhya`
- `predicate_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `predicate_type(&ami, i: songkhya) -> SynType`
- `predicate_bound_count(&ami, i: songkhya) -> songkhya`
- `where_to_string(&ami, out: &bodlano nijlekha) -> songkhya`

#### SynBound (9)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `flags(&ami) -> songkhya`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `path(&ami) -> SynPath`
- `lifetime(&ami, out: &bodlano nijlekha) -> bul`
- `captured_count(&ami) -> songkhya`
- `captured_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `lifetimes_text(&ami, out: &bodlano nijlekha) -> bul`

#### SynExpr (41)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `flags(&ami) -> songkhya`
- `attr_count(&ami) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `label(&ami, out: &bodlano nijlekha) -> bul`
- `text(&ami, out: &bodlano nijlekha) -> bul`
- `op(&ami, out: &bodlano nijlekha) -> bul`
- `binop(&ami) -> songkhya`
- `unop(&ami) -> songkhya`
- `lit_kind(&ami) -> songkhya`
- `lit(&ami) -> SynLit`
- `child1(&ami) -> SynExpr`
- `child2(&ami) -> SynExpr`
- `elem_count(&ami) -> songkhya`
- `elem_at(&ami, i: songkhya) -> SynExpr`
- `path(&ami) -> SynPath`
- `macro_tokens(&ami, out: &bodlano nijlekha) -> bul`
- `type_node(&ami) -> SynType`
- `pat(&ami) -> SynPat`
- `block(&ami) -> SynBlock`
- `else_expr(&ami) -> SynExpr`
- `arm_count(&ami) -> songkhya`
- `arm_pat(&ami, i: songkhya) -> SynPat`
- `arm_body(&ami, i: songkhya) -> SynExpr`
- `arm_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_count(&ami) -> songkhya`
- `field_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_expr(&ami, i: songkhya) -> SynExpr`
- `field_shorthand(&ami, i: songkhya) -> bul`
- `has_rest(&ami) -> bul`
- `rest_expr(&ami) -> SynExpr`
- `param_count(&ami) -> songkhya`
- `param_pat(&ami, i: songkhya) -> SynPat`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`

#### SynPat (25)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `flags(&ami) -> songkhya`
- `attr_count(&ami) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `lit(&ami) -> SynLit`
- `child(&ami) -> SynPat`
- `elem_count(&ami) -> songkhya`
- `elem_at(&ami, i: songkhya) -> SynPat`
- `path(&ami) -> SynPath`
- `guard_expr(&ami) -> SynExpr`
- `type_node(&ami) -> SynType`
- `range_start(&ami) -> SynExpr`
- `range_end(&ami) -> SynExpr`
- `block(&ami) -> SynBlock`
- `field_count(&ami) -> songkhya`
- `field_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_pat(&ami, i: songkhya) -> SynPat`
- `field_shorthand(&ami, i: songkhya) -> bul`
- `has_rest(&ami) -> bul`

#### SynStmt (16)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `flags(&ami) -> songkhya`
- `attr_count(&ami) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `semi(&ami) -> bul`
- `pat(&ami) -> SynPat`
- `init_expr(&ami) -> SynExpr`
- `else_block(&ami) -> SynBlock`
- `expr(&ami) -> SynExpr`
- `item(&ami) -> SynItem`
- `path(&ami) -> SynPath`

#### SynBlock (8)

- `is_empty(&ami) -> bul`
- `attr_count(&ami) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `stmt_count(&ami) -> songkhya`
- `stmt_at(&ami, i: songkhya) -> SynStmt`

#### SynLit (16)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `text(&ami, out: &bodlano nijlekha) -> bul`
- `suffix(&ami, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`
- `value_string(&ami, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`
- `value_bytes(&ami, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`
- `value_char(&ami, err: &bodlano SynError) -> songkhya`
- `value_byte(&ami, err: &bodlano SynError) -> songkhya`
- `value_bool(&ami, err: &bodlano SynError) -> bul`
- `base10_digits(&ami, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`
- `parse_i64(&ami, err: &bodlano SynError) -> songkhya`
- `parse_u64(&ami, err: &bodlano SynError) -> osongkhya64`
- `parse_f64(&ami, err: &bodlano SynError) -> doshomik64`

#### SynUseTree (15)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `leading_colon(&ami) -> bul`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `nam(&ami, out: &bodlano nijlekha) -> bul`
- `rename(&ami, out: &bodlano nijlekha) -> bul`
- `child(&ami) -> SynUseTree`
- `item_count(&ami) -> songkhya`
- `item_at(&ami, i: songkhya) -> SynUseTree`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `flatten_count(&ami) -> songkhya`
- `flatten_path(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `flatten_rename(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`

#### SynDeriveInput (64)

- `is_empty(&ami) -> bul`
- `data_kind(&ami) -> songkhya`
- `data_dhoron(&ami) -> songkhya`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `nam(&ami, out: &bodlano nijlekha) -> bul`
- `vis(&ami) -> songkhya`
- `vis_text(&ami, out: &bodlano nijlekha) -> bul`
- `attr_count(&ami) -> songkhya`
- `attr_path(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_tokens(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `attr_meta(&ami, i: songkhya) -> songkhya`
- `attr(&ami, i: songkhya) -> SynMeta`
- `attribute(&ami, i: songkhya) -> SynAttribute`
- `derive_count(&ami) -> songkhya`
- `derive_path(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `generics_node(&ami) -> SynGenerics`
- `where_node(&ami) -> SynGenerics`
- `fields_kind(&ami) -> songkhya`
- `semi_token(&ami) -> bul`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `impl_generics(&ami, out: &bodlano nijlekha) -> songkhya`
- `ty_generics(&ami, out: &bodlano nijlekha) -> songkhya`
- `type_generics(&ami, out: &bodlano nijlekha) -> songkhya`
- `turbofish(&ami, out: &bodlano nijlekha) -> songkhya`
- `where_clause(&ami, out: &bodlano nijlekha) -> songkhya`
- `field_count(&ami) -> songkhya`
- `field_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_vis(&ami, i: songkhya) -> songkhya`
- `field_vis_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_type_node(&ami, i: songkhya) -> SynType`
- `field_type_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `field_attr_count(&ami, i: songkhya) -> songkhya`
- `field_attr_path(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `field_attr_tokens(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `field_attr_meta(&ami, i: songkhya, j: songkhya) -> songkhya`
- `field_attr(&ami, i: songkhya, j: songkhya) -> SynMeta`
- `field_has_default(&ami, i: songkhya) -> bul`
- `field_default_expr(&ami, i: songkhya) -> SynExpr`
- `field_default_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_count(&ami) -> songkhya`
- `variant_name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_fields_kind(&ami, i: songkhya) -> songkhya`
- `variant_attr_count(&ami, i: songkhya) -> songkhya`
- `variant_attr_path(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_attr_tokens(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_attr_meta(&ami, i: songkhya, j: songkhya) -> songkhya`
- `variant_attr(&ami, i: songkhya, j: songkhya) -> SynMeta`
- `variant_discriminant_expr(&ami, i: songkhya) -> SynExpr`
- `variant_discriminant_text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_count(&ami, i: songkhya) -> songkhya`
- `variant_field_name(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_vis(&ami, i: songkhya, j: songkhya) -> songkhya`
- `variant_field_vis_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_type_node(&ami, i: songkhya, j: songkhya) -> SynType`
- `variant_field_type_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_attr_count(&ami, i: songkhya, j: songkhya) -> songkhya`
- `variant_field_attr_path(&ami, i: songkhya, j: songkhya, k: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_attr_tokens(&ami, i: songkhya, j: songkhya, k: songkhya, out: &bodlano nijlekha) -> bul`
- `variant_field_attr_meta(&ami, i: songkhya, j: songkhya, k: songkhya) -> songkhya`
- `variant_field_attr(&ami, i: songkhya, j: songkhya, k: songkhya) -> SynMeta`
- `variant_field_has_default(&ami, i: songkhya, j: songkhya) -> bul`
- `variant_field_default_expr(&ami, i: songkhya, j: songkhya) -> SynExpr`
- `variant_field_default_text(&ami, i: songkhya, j: songkhya, out: &bodlano nijlekha) -> bul`

#### SynMeta (29)

- `is_empty(&ami) -> bul`
- `kind(&ami) -> songkhya`
- `dhoron(&ami) -> songkhya`
- `is_path(&ami) -> bul`
- `is_list(&ami) -> bul`
- `is_name_value(&ami) -> bul`
- `is_inner(&ami) -> bul`
- `is_doc_comment(&ami) -> bul`
- `delimiter(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `path_text(&ami, out: &bodlano nijlekha) -> bul`
- `path(&ami) -> SynPath`
- `tokens_text(&ami, out: &bodlano nijlekha) -> bul`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`
- `lekha_koro(&ami, out: &bodlano nijlekha) -> songkhya`
- `require_path_only(&ami, err: &bodlano SynError) -> bul`
- `require_list(&ami, err: &bodlano SynError) -> bul`
- `require_name_value(&ami, err: &bodlano SynError) -> bul`
- `list_count(&ami, err: &bodlano SynError) -> songkhya`
- `list_item(&ami, i: songkhya, err: &bodlano SynError) -> SynMeta`
- `value_expr(&ami, err: &bodlano SynError) -> SynExpr`
- `value_lit(&ami, err: &bodlano SynError) -> SynLit`
- `parse_args_expr(&ami, err: &bodlano SynError) -> SynExpr`
- `parse_args_type(&ami, err: &bodlano SynError) -> SynType`
- `parse_args_lit(&ami, err: &bodlano SynError) -> SynLit`
- `parse_args_path(&ami, err: &bodlano SynError) -> SynPath`
- `parse_args_path_count(&ami, err: &bodlano SynError) -> songkhya`
- `parse_args_path_at(&ami, i: songkhya, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`

#### SynAttribute (6)

- `is_empty(&ami) -> bul`
- `is_inner(&ami) -> bul`
- `style(&ami) -> songkhya`
- `meta(&ami) -> SynMeta`
- `path_text(&ami, out: &bodlano nijlekha) -> bul`
- `to_string(&ami, out: &bodlano nijlekha) -> songkhya`

#### SynQuote (23)

- `is_empty(&ami) -> bul`
- `unused_count(&ami) -> songkhya`
- `bind(&bodlano ami, name: &lekha, value: &lekha, err: &bodlano SynError) -> bul`
- `bind_as(&bodlano ami, name: &lekha, value: &lekha, kind: songkhya, err: &bodlano SynError) -> bul`
- `bind_list(&bodlano ami, name: &lekha, value: &lekha, err: &bodlano SynError) -> bul`
- `bind_list_as(&bodlano ami, name: &lekha, value: &lekha, kind: songkhya, err: &bodlano SynError) -> bul`
- `bind_list_empty(&bodlano ami, name: &lekha, err: &bodlano SynError) -> bul`
- `render(&ami, out: &bodlano nijlekha, err: &bodlano SynError) -> bul`
- `parse_expr(&ami, err: &bodlano SynError) -> SynExpr`
- `parse_type(&ami, err: &bodlano SynError) -> SynType`
- `parse_pat(&ami, err: &bodlano SynError) -> SynPat`
- `parse_path(&ami, err: &bodlano SynError) -> SynPath`
- `parse_generics(&ami, err: &bodlano SynError) -> SynGenerics`
- `parse_bound(&ami, err: &bodlano SynError) -> SynBound`
- `parse_stmt(&ami, err: &bodlano SynError) -> SynStmt`
- `parse_block(&ami, err: &bodlano SynError) -> SynBlock`
- `parse_lit(&ami, err: &bodlano SynError) -> SynLit`
- `parse_meta(&ami, err: &bodlano SynError) -> SynMeta`
- `parse_attribute(&ami, err: &bodlano SynError) -> SynAttribute`
- `parse_use_tree(&ami, err: &bodlano SynError) -> SynUseTree`
- `parse_derive_input(&ami, err: &bodlano SynError) -> SynDeriveInput`
- `parse_file(&ami, err: &bodlano SynError) -> SynFile`
- `parse_item(&ami, err: &bodlano SynError) -> SynItem`

#### SynCustomKeyword (9)

- `is_empty(&ami) -> bul`
- `name(&ami, out: &bodlano nijlekha) -> bul`
- `display(&ami, out: &bodlano nijlekha) -> bul`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `peek(&ami, input: &SynParseInput) -> bul`
- `peek2(&ami, input: &SynParseInput) -> bul`
- `parse(&ami, input: &bodlano SynParseInput, err: &bodlano SynError) -> bul`
- `to_tokens(&ami, out: &bodlano nijlekha) -> bul`

#### SynCustomPunctuation (9)

- `is_empty(&ami) -> bul`
- `text(&ami, out: &bodlano nijlekha) -> bul`
- `display(&ami, out: &bodlano nijlekha) -> bul`
- `len(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `peek(&ami, input: &SynParseInput) -> bul`
- `parse(&ami, input: &bodlano SynParseInput, err: &bodlano SynError) -> bul`
- `to_tokens(&ami, out: &bodlano nijlekha) -> bul`

#### SynParseInput (10)

- `is_empty(&ami) -> bul`
- `index(&ami) -> songkhya`
- `line(&ami) -> songkhya`
- `col(&ami) -> songkhya`
- `peek_ident(&ami, name: &lekha) -> bul`
- `eat_ident(&bodlano ami, name: &lekha) -> bul`
- `peek_punct_text(&ami, text: &lekha) -> bul`
- `eat_punct_text(&bodlano ami, text: &lekha) -> bul`
- `bump(&bodlano ami) -> bul`
- `remaining(&ami, out: &bodlano nijlekha) -> bul`

#### SynVisit (11)

- `count(&ami) -> songkhya`
- `ghotona_sonkha(&ami) -> songkhya`
- `is_empty(&ami) -> bul`
- `kind(&ami, i: songkhya) -> songkhya`
- `dhoron(&ami, i: songkhya) -> songkhya`
- `depth(&ami, i: songkhya) -> songkhya`
- `line(&ami, i: songkhya) -> songkhya`
- `col(&ami, i: songkhya) -> songkhya`
- `text(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `name(&ami, i: songkhya, out: &bodlano nijlekha) -> bul`
- `count_kind(&ami, kind: songkhya) -> songkhya`

#### SynMetaIter (7)

- `is_empty(&ami) -> bul`
- `count(&ami) -> songkhya`
- `index(&ami) -> songkhya`
- `remaining(&ami) -> songkhya`
- `reset(&bodlano ami) -> songkhya`
- `next(&bodlano ami, err: &bodlano SynError) -> SynMeta`
- `poroborti(&bodlano ami, err: &bodlano SynError) -> SynMeta`

### Constants (486)

- `SYN_TOK_IDENT = 1`
- `SYN_TOK_LIFETIME = 2`
- `SYN_TOK_LITERAL = 3`
- `SYN_TOK_PUNCT = 4`
- `SYN_TOK_GROUP = 5`
- `SYN_TOK_DOC = 6`
- `token_porichoy = 1`
- `token_jibonkal = 2`
- `token_akkhrik = 3`
- `token_biram = 4`
- `token_dol = 5`
- `token_nothi = 6`
- `SYN_DELIM_PAREN = 1`
- `SYN_DELIM_BRACKET = 2`
- `SYN_DELIM_BRACE = 3`
- `SYN_DELIM_NONE = 0`
- `SYN_LIT_STR = 1`
- `SYN_LIT_BYTE_STR = 2`
- `SYN_LIT_C_STR = 3`
- `SYN_LIT_RAW_STR = 4`
- `SYN_LIT_CHAR = 5`
- `SYN_LIT_BYTE = 6`
- `SYN_LIT_INT = 7`
- `SYN_LIT_FLOAT = 8`
- `SYN_ITEM_USE = 1`
- `SYN_ITEM_FN = 2`
- `SYN_ITEM_STRUCT = 3`
- `SYN_ITEM_ENUM = 4`
- `SYN_ITEM_IMPL = 5`
- `SYN_ITEM_TRAIT = 6`
- `SYN_ITEM_CONST = 7`
- `SYN_ITEM_STATIC = 8`
- `SYN_ITEM_TYPE = 9`
- `SYN_ITEM_MOD = 10`
- `SYN_ITEM_UNION = 11`
- `SYN_ITEM_MACRO = 12`
- `SYN_ITEM_EXTERN_CRATE = 13`
- `SYN_ITEM_FOREIGN_MOD = 14`
- `SYN_ITEM_TRAIT_ALIAS = 15`
- `SYN_ITEM_VERBATIM = 16`
- `SYN_VIS_INHERITED = 0`
- `SYN_VIS_PUBLIC = 1`
- `SYN_VIS_RESTRICTED = 2`
- `SYN_META_PATH = 1`
- `SYN_META_LIST = 2`
- `SYN_META_NAME_VALUE = 3`
- `SYN_ATTR_OUTER = 0`
- `SYN_ATTR_INNER = 1`
- `SYN_PARSE_AS_EXPR = 1`
- `SYN_PARSE_AS_TYPE = 2`
- `SYN_PARSE_AS_PATH = 3`
- `SYN_PARSE_AS_META = 4`
- `SYN_PARSE_AS_LIT = 5`
- `SYN_PARSE_AS_PATH_LIST = 6`
- `SYN_PARSE_AS_META_LIST = 7`
- `SYN_QUOTE_AS_ITEM = 8`
- `SYN_QUOTE_AS_DERIVE_INPUT = 9`
- `SYN_QUOTE_AS_GENERICS = 10`
- `SYN_QUOTE_AS_BOUND = 11`
- `SYN_QUOTE_AS_STMT = 12`
- `SYN_QUOTE_AS_BLOCK = 13`
- `SYN_QUOTE_AS_ATTRIBUTE = 14`
- `SYN_QUOTE_AS_FILE = 15`
- `SYN_QUOTE_AS_USE_TREE = 16`
- `SYN_QUOTE_AS_PAT = 17`
- `SYN_QUOTE_BIND_TOKEN = 0`
- `SYN_QUOTE_BIND_IDENT = 1`
- `SYN_QUOTE_BIND_TYPE = 2`
- `SYN_QUOTE_BIND_EXPR = 3`
- `SYN_QUOTE_BIND_LIT = 4`
- `SYN_QUOTE_BIND_PATH = 5`
- `SYN_MEMBER_FIELD = 1`
- `SYN_MEMBER_VARIANT = 2`
- `SYN_MEMBER_FN = 3`
- `SYN_MEMBER_CONST = 4`
- `SYN_MEMBER_TYPE = 5`
- `SYN_MEMBER_ITEM = 6`
- `SYN_MEMBER_MACRO = 7`
- `SYN_ERR_NONE = 0`
- `SYN_ERR_UNTERMINATED_STRING = 1`
- `SYN_ERR_UNTERMINATED_COMMENT = 2`
- `SYN_ERR_UNTERMINATED_CHAR = 3`
- `SYN_ERR_UNMATCHED_DELIMITER = 4`
- `SYN_ERR_UNEXPECTED_CHAR = 5`
- `SYN_ERR_EXPECTED_IDENT = 6`
- `SYN_ERR_EXPECTED_TOKEN = 7`
- `SYN_ERR_UNEXPECTED_EOF = 8`
- `SYN_ERR_INVALID_LITERAL = 9`
- `SYN_FLAG_CONST = 1`
- `SYN_FLAG_ASYNC = 2`
- `SYN_FLAG_UNSAFE = 4`
- `SYN_FLAG_EXTERN = 8`
- `SYN_FLAG_MUT = 16`
- `SYN_FLAG_NEGATIVE_IMPL = 32`
- `SYN_FLAG_UNIT = 64`
- `SYN_FLAG_TUPLE = 128`
- `SYN_FLAG_NAMED = 256`
- `SYN_FLAG_INLINE_MOD = 512`
- `SYN_FLAG_DEFAULT = 1024`
- `SYN_TYPE_ARRAY = 1`
- `SYN_TYPE_FN_PTR = 2`
- `SYN_TYPE_GROUP = 3`
- `SYN_TYPE_IMPL_TRAIT = 4`
- `SYN_TYPE_INFER = 5`
- `SYN_TYPE_MACRO = 6`
- `SYN_TYPE_NEVER = 7`
- `SYN_TYPE_PAREN = 8`
- `SYN_TYPE_PATH = 9`
- `SYN_TYPE_PTR = 10`
- `SYN_TYPE_REFERENCE = 11`
- `SYN_TYPE_SLICE = 12`
- `SYN_TYPE_TRAIT_OBJECT = 13`
- `SYN_TYPE_TUPLE = 14`
- `SYN_TYPE_VERBATIM = 15`
- `SYN_ARGS_NONE = 0`
- `SYN_ARGS_ANGLE = 1`
- `SYN_ARGS_PAREN = 2`
- `SYN_GARG_LIFETIME = 1`
- `SYN_GARG_TYPE = 2`
- `SYN_GARG_CONST = 3`
- `SYN_GARG_ASSOC_TYPE = 4`
- `SYN_GARG_ASSOC_CONST = 5`
- `SYN_GARG_CONSTRAINT = 6`
- `SYN_PARAM_LIFETIME = 1`
- `SYN_PARAM_TYPE = 2`
- `SYN_PARAM_CONST = 3`
- `SYN_BOUND_TRAIT = 1`
- `SYN_BOUND_LIFETIME = 2`
- `SYN_BOUND_PRECISE_CAPTURE = 3`
- `SYN_BOUND_VERBATIM = 4`
- `SYN_PRED_LIFETIME = 1`
- `SYN_PRED_TYPE = 2`
- `SYN_PRED_VERBATIM = 3`
- `SYN_ARG_TYPED = 1`
- `SYN_ARG_RECEIVER = 2`
- `SYN_NFLAG_MUT = 1`
- `SYN_NFLAG_UNSAFE = 2`
- `SYN_NFLAG_EXTERN = 4`
- `SYN_NFLAG_VARIADIC = 8`
- `SYN_NFLAG_DYN = 16`
- `SYN_NFLAG_LEADING_COLON = 32`
- `SYN_NFLAG_TURBOFISH = 64`
- `SYN_NFLAG_MAYBE = 128`
- `SYN_NFLAG_PAREN_BOUND = 256`
- `SYN_NFLAG_HAS_QSELF = 512`
- `SYN_NFLAG_HAS_DEFAULT = 1024`
- `SYN_NFLAG_CONST_MOD = 2048`
- `SYN_NFLAG_RECEIVER_REF = 4096`
- `SYN_NFLAG_RECEIVER_MUT = 8192`
- `SYN_NFLAG_HAS_LT = 16384`
- `SYN_NFLAG_TRAILING_PLUS = 32768`
- `SYN_EXPR_ARRAY = 1`
- `SYN_EXPR_ASSIGN = 2`
- `SYN_EXPR_ASYNC = 3`
- `SYN_EXPR_AWAIT = 4`
- `SYN_EXPR_BINARY = 5`
- `SYN_EXPR_BLOCK = 6`
- `SYN_EXPR_BREAK = 7`
- `SYN_EXPR_CALL = 8`
- `SYN_EXPR_CAST = 9`
- `SYN_EXPR_CLOSURE = 10`
- `SYN_EXPR_CONST = 11`
- `SYN_EXPR_CONTINUE = 12`
- `SYN_EXPR_FIELD = 13`
- `SYN_EXPR_FOR_LOOP = 14`
- `SYN_EXPR_GROUP = 15`
- `SYN_EXPR_IF = 16`
- `SYN_EXPR_INDEX = 17`
- `SYN_EXPR_INFER = 18`
- `SYN_EXPR_LET = 19`
- `SYN_EXPR_LIT = 20`
- `SYN_EXPR_LOOP = 21`
- `SYN_EXPR_MACRO = 22`
- `SYN_EXPR_MATCH = 23`
- `SYN_EXPR_METHOD_CALL = 24`
- `SYN_EXPR_PAREN = 25`
- `SYN_EXPR_PATH = 26`
- `SYN_EXPR_RANGE = 27`
- `SYN_EXPR_RAW_ADDR = 28`
- `SYN_EXPR_REFERENCE = 29`
- `SYN_EXPR_REPEAT = 30`
- `SYN_EXPR_RETURN = 31`
- `SYN_EXPR_STRUCT = 32`
- `SYN_EXPR_TRY = 33`
- `SYN_EXPR_TRY_BLOCK = 34`
- `SYN_EXPR_TUPLE = 35`
- `SYN_EXPR_UNARY = 36`
- `SYN_EXPR_UNSAFE = 37`
- `SYN_EXPR_VERBATIM = 38`
- `SYN_EXPR_WHILE = 39`
- `SYN_EXPR_YIELD = 40`
- `SYN_PAT_CONST = 1`
- `SYN_PAT_GUARD = 2`
- `SYN_PAT_IDENT = 3`
- `SYN_PAT_LIT = 4`
- `SYN_PAT_MACRO = 5`
- `SYN_PAT_OR = 6`
- `SYN_PAT_PAREN = 7`
- `SYN_PAT_PATH = 8`
- `SYN_PAT_RANGE = 9`
- `SYN_PAT_REFERENCE = 10`
- `SYN_PAT_REST = 11`
- `SYN_PAT_SLICE = 12`
- `SYN_PAT_STRUCT = 13`
- `SYN_PAT_TUPLE = 14`
- `SYN_PAT_TUPLE_STRUCT = 15`
- `SYN_PAT_TYPE = 16`
- `SYN_PAT_VERBATIM = 17`
- `SYN_PAT_WILD = 18`
- `SYN_STMT_LOCAL = 1`
- `SYN_STMT_ITEM = 2`
- `SYN_STMT_EXPR = 3`
- `SYN_STMT_MACRO = 4`
- `SYN_BINOP_ADD = 1`
- `SYN_BINOP_SUB = 2`
- `SYN_BINOP_MUL = 3`
- `SYN_BINOP_DIV = 4`
- `SYN_BINOP_REM = 5`
- `SYN_BINOP_AND = 6`
- `SYN_BINOP_OR = 7`
- `SYN_BINOP_BIT_XOR = 8`
- `SYN_BINOP_BIT_AND = 9`
- `SYN_BINOP_BIT_OR = 10`
- `SYN_BINOP_SHL = 11`
- `SYN_BINOP_SHR = 12`
- `SYN_BINOP_EQ = 13`
- `SYN_BINOP_LT = 14`
- `SYN_BINOP_LE = 15`
- `SYN_BINOP_NE = 16`
- `SYN_BINOP_GE = 17`
- `SYN_BINOP_GT = 18`
- `SYN_BINOP_ADD_ASSIGN = 19`
- `SYN_BINOP_SUB_ASSIGN = 20`
- `SYN_BINOP_MUL_ASSIGN = 21`
- `SYN_BINOP_DIV_ASSIGN = 22`
- `SYN_BINOP_REM_ASSIGN = 23`
- `SYN_BINOP_BIT_XOR_ASSIGN = 24`
- `SYN_BINOP_BIT_AND_ASSIGN = 25`
- `SYN_BINOP_BIT_OR_ASSIGN = 26`
- `SYN_BINOP_SHL_ASSIGN = 27`
- `SYN_BINOP_SHR_ASSIGN = 28`
- `SYN_UNOP_DEREF = 1`
- `SYN_UNOP_NOT = 2`
- `SYN_UNOP_NEG = 3`
- `SYN_LIT_BOOL = 9`
- `SYN_EFLAG_SEMI = 32768`
- `SYN_EFLAG_HAS_ELSE = 65536`
- `SYN_EFLAG_REST = 131072`
- `SYN_EFLAG_SHORTHAND = 262144`
- `SYN_EFLAG_REF = 524288`
- `SYN_EFLAG_LEADING_OR = 1048576`
- `SYN_EFLAG_MOVE = 2097152`
- `SYN_EFLAG_COMMA = 4194304`
- `SYN_EFLAG_CLOSED_RANGE = 8388608`
- `SYN_EFLAG_ASYNC = 16777216`
- `SYN_EFLAG_CONST = 33554432`
- `SYN_LIT_VERBATIM = 10`
- `SYN_USE_PATH = 1`
- `SYN_USE_NAME = 2`
- `SYN_USE_RENAME = 3`
- `SYN_USE_GLOB = 4`
- `SYN_USE_GROUP = 5`
- `SYN_DATA_STRUCT = 1`
- `SYN_DATA_ENUM = 2`
- `SYN_DATA_UNION = 3`
- `data_kathamo = 1`
- `data_gonona = 2`
- `data_milon = 3`
- `SYN_FIELDS_NAMED = 1`
- `SYN_FIELDS_UNNAMED = 2`
- `SYN_FIELDS_UNIT = 3`
- `SYN_PFLAG_TRAILING_COMMA = 67108864`
- `SYN_XID_START_RANGES = 684`
- `SYN_XID_CONT_RANGES = 800`
- `SYN_VISIT_ABI = 1`
- `SYN_VISIT_ANGLE_BRACKETED_GENERIC_ARGUMENTS = 2`
- `SYN_VISIT_ARM = 3`
- `SYN_VISIT_ASSOC_CONST = 4`
- `SYN_VISIT_ASSOC_TYPE = 5`
- `SYN_VISIT_ATTR_STYLE = 6`
- `SYN_VISIT_ATTRIBUTE = 7`
- `SYN_VISIT_BIN_OP = 8`
- `SYN_VISIT_BLOCK = 9`
- `SYN_VISIT_BOUND_LIFETIMES = 10`
- `SYN_VISIT_CAPTURED_PARAM = 11`
- `SYN_VISIT_CONST_PARAM = 12`
- `SYN_VISIT_CONSTRAINT = 13`
- `SYN_VISIT_DATA = 14`
- `SYN_VISIT_DATA_ENUM = 15`
- `SYN_VISIT_DATA_STRUCT = 16`
- `SYN_VISIT_DATA_UNION = 17`
- `SYN_VISIT_DERIVE_INPUT = 18`
- `SYN_VISIT_EXPR = 19`
- `SYN_VISIT_EXPR_ARRAY = 20`
- `SYN_VISIT_EXPR_ASSIGN = 21`
- `SYN_VISIT_EXPR_ASYNC = 22`
- `SYN_VISIT_EXPR_AWAIT = 23`
- `SYN_VISIT_EXPR_BINARY = 24`
- `SYN_VISIT_EXPR_BLOCK = 25`
- `SYN_VISIT_EXPR_BREAK = 26`
- `SYN_VISIT_EXPR_CALL = 27`
- `SYN_VISIT_EXPR_CAST = 28`
- `SYN_VISIT_EXPR_CLOSURE = 29`
- `SYN_VISIT_EXPR_CONST = 30`
- `SYN_VISIT_EXPR_CONTINUE = 31`
- `SYN_VISIT_EXPR_FIELD = 32`
- `SYN_VISIT_EXPR_FOR_LOOP = 33`
- `SYN_VISIT_EXPR_GROUP = 34`
- `SYN_VISIT_EXPR_IF = 35`
- `SYN_VISIT_EXPR_INDEX = 36`
- `SYN_VISIT_EXPR_INFER = 37`
- `SYN_VISIT_EXPR_LET = 38`
- `SYN_VISIT_EXPR_LIT = 39`
- `SYN_VISIT_EXPR_LOOP = 40`
- `SYN_VISIT_EXPR_MACRO = 41`
- `SYN_VISIT_EXPR_MATCH = 42`
- `SYN_VISIT_EXPR_METHOD_CALL = 43`
- `SYN_VISIT_EXPR_PAREN = 44`
- `SYN_VISIT_EXPR_PATH = 45`
- `SYN_VISIT_EXPR_RANGE = 46`
- `SYN_VISIT_EXPR_RAW_ADDR = 47`
- `SYN_VISIT_EXPR_REFERENCE = 48`
- `SYN_VISIT_EXPR_REPEAT = 49`
- `SYN_VISIT_EXPR_RETURN = 50`
- `SYN_VISIT_EXPR_STRUCT = 51`
- `SYN_VISIT_EXPR_TRY = 52`
- `SYN_VISIT_EXPR_TRY_BLOCK = 53`
- `SYN_VISIT_EXPR_TUPLE = 54`
- `SYN_VISIT_EXPR_UNARY = 55`
- `SYN_VISIT_EXPR_UNSAFE = 56`
- `SYN_VISIT_EXPR_WHILE = 57`
- `SYN_VISIT_EXPR_YIELD = 58`
- `SYN_VISIT_FIELD = 59`
- `SYN_VISIT_FIELD_PAT = 60`
- `SYN_VISIT_FIELD_VALUE = 61`
- `SYN_VISIT_FIELDS = 62`
- `SYN_VISIT_FIELDS_NAMED = 63`
- `SYN_VISIT_FIELDS_UNNAMED = 64`
- `SYN_VISIT_FILE = 65`
- `SYN_VISIT_FN_ARG = 66`
- `SYN_VISIT_FN_PTR_VARIADIC = 67`
- `SYN_VISIT_FOREIGN_ITEM = 68`
- `SYN_VISIT_FOREIGN_ITEM_FN = 69`
- `SYN_VISIT_FOREIGN_ITEM_MACRO = 70`
- `SYN_VISIT_FOREIGN_ITEM_STATIC = 71`
- `SYN_VISIT_FOREIGN_ITEM_TYPE = 72`
- `SYN_VISIT_FRONTMATTER = 73`
- `SYN_VISIT_GENERIC_ARGUMENT = 74`
- `SYN_VISIT_GENERIC_PARAM = 75`
- `SYN_VISIT_GENERICS = 76`
- `SYN_VISIT_IDENT = 77`
- `SYN_VISIT_IMPL_ITEM = 78`
- `SYN_VISIT_IMPL_ITEM_CONST = 79`
- `SYN_VISIT_IMPL_ITEM_FN = 80`
- `SYN_VISIT_IMPL_ITEM_MACRO = 81`
- `SYN_VISIT_IMPL_ITEM_TYPE = 82`
- `SYN_VISIT_INDEX = 83`
- `SYN_VISIT_ITEM = 84`
- `SYN_VISIT_ITEM_CONST = 85`
- `SYN_VISIT_ITEM_ENUM = 86`
- `SYN_VISIT_ITEM_EXTERN_CRATE = 87`
- `SYN_VISIT_ITEM_FN = 88`
- `SYN_VISIT_ITEM_FOREIGN_MOD = 89`
- `SYN_VISIT_ITEM_IMPL = 90`
- `SYN_VISIT_ITEM_MACRO = 91`
- `SYN_VISIT_ITEM_MOD = 92`
- `SYN_VISIT_ITEM_STATIC = 93`
- `SYN_VISIT_ITEM_STRUCT = 94`
- `SYN_VISIT_ITEM_TRAIT = 95`
- `SYN_VISIT_ITEM_TRAIT_ALIAS = 96`
- `SYN_VISIT_ITEM_TYPE = 97`
- `SYN_VISIT_ITEM_UNION = 98`
- `SYN_VISIT_ITEM_USE = 99`
- `SYN_VISIT_LABEL = 100`
- `SYN_VISIT_LIFETIME = 101`
- `SYN_VISIT_LIFETIME_PARAM = 102`
- `SYN_VISIT_LIT = 103`
- `SYN_VISIT_LIT_BOOL = 104`
- `SYN_VISIT_LIT_BYTE = 105`
- `SYN_VISIT_LIT_BYTE_STR = 106`
- `SYN_VISIT_LIT_CHAR = 107`
- `SYN_VISIT_LIT_CSTR = 108`
- `SYN_VISIT_LIT_FLOAT = 109`
- `SYN_VISIT_LIT_INT = 110`
- `SYN_VISIT_LIT_STR = 111`
- `SYN_VISIT_LOCAL = 112`
- `SYN_VISIT_LOCAL_INIT = 113`
- `SYN_VISIT_MACRO = 114`
- `SYN_VISIT_MACRO_DELIMITER = 115`
- `SYN_VISIT_MEMBER = 116`
- `SYN_VISIT_META = 117`
- `SYN_VISIT_META_LIST = 118`
- `SYN_VISIT_META_NAME_VALUE = 119`
- `SYN_VISIT_NAMED_ARG = 120`
- `SYN_VISIT_PARENTHESIZED_GENERIC_ARGUMENTS = 121`
- `SYN_VISIT_PAT = 122`
- `SYN_VISIT_PAT_GUARD = 123`
- `SYN_VISIT_PAT_IDENT = 124`
- `SYN_VISIT_PAT_OR = 125`
- `SYN_VISIT_PAT_PAREN = 126`
- `SYN_VISIT_PAT_REFERENCE = 127`
- `SYN_VISIT_PAT_REST = 128`
- `SYN_VISIT_PAT_SLICE = 129`
- `SYN_VISIT_PAT_STRUCT = 130`
- `SYN_VISIT_PAT_TUPLE = 131`
- `SYN_VISIT_PAT_TUPLE_STRUCT = 132`
- `SYN_VISIT_PAT_TYPE = 133`
- `SYN_VISIT_PAT_WILD = 134`
- `SYN_VISIT_PATH = 135`
- `SYN_VISIT_PATH_ARGUMENTS = 136`
- `SYN_VISIT_PATH_SEGMENT = 137`
- `SYN_VISIT_POINTER_MUTABILITY = 138`
- `SYN_VISIT_PRECISE_CAPTURE = 139`
- `SYN_VISIT_PREDICATE_LIFETIME = 140`
- `SYN_VISIT_PREDICATE_TYPE = 141`
- `SYN_VISIT_QSELF = 142`
- `SYN_VISIT_RANGE_LIMITS = 143`
- `SYN_VISIT_RECEIVER = 144`
- `SYN_VISIT_RECEIVER_KIND = 145`
- `SYN_VISIT_RETURN_TYPE = 146`
- `SYN_VISIT_SAFETY = 147`
- `SYN_VISIT_SIGNATURE = 148`
- `SYN_VISIT_STATIC_MUTABILITY = 149`
- `SYN_VISIT_STMT = 150`
- `SYN_VISIT_STMT_MACRO = 151`
- `SYN_VISIT_TOKEN_STREAM = 152`
- `SYN_VISIT_TRAIT_BOUND = 153`
- `SYN_VISIT_TRAIT_ITEM = 154`
- `SYN_VISIT_TRAIT_ITEM_CONST = 155`
- `SYN_VISIT_TRAIT_ITEM_FN = 156`
- `SYN_VISIT_TRAIT_ITEM_MACRO = 157`
- `SYN_VISIT_TRAIT_ITEM_TYPE = 158`
- `SYN_VISIT_TYPE = 159`
- `SYN_VISIT_TYPE_ARRAY = 160`
- `SYN_VISIT_TYPE_FN_PTR = 161`
- `SYN_VISIT_TYPE_GROUP = 162`
- `SYN_VISIT_TYPE_IMPL_TRAIT = 163`
- `SYN_VISIT_TYPE_INFER = 164`
- `SYN_VISIT_TYPE_MACRO = 165`
- `SYN_VISIT_TYPE_NEVER = 166`
- `SYN_VISIT_TYPE_PARAM = 167`
- `SYN_VISIT_TYPE_PARAM_BOUND = 168`
- `SYN_VISIT_TYPE_PAREN = 169`
- `SYN_VISIT_TYPE_PATH = 170`
- `SYN_VISIT_TYPE_PTR = 171`
- `SYN_VISIT_TYPE_REFERENCE = 172`
- `SYN_VISIT_TYPE_SLICE = 173`
- `SYN_VISIT_TYPE_TRAIT_OBJECT = 174`
- `SYN_VISIT_TYPE_TUPLE = 175`
- `SYN_VISIT_UN_OP = 176`
- `SYN_VISIT_USE_GLOB = 177`
- `SYN_VISIT_USE_GROUP = 178`
- `SYN_VISIT_USE_NAME = 179`
- `SYN_VISIT_USE_PATH = 180`
- `SYN_VISIT_USE_RENAME = 181`
- `SYN_VISIT_USE_TREE = 182`
- `SYN_VISIT_VARIADIC = 183`
- `SYN_VISIT_VARIANT = 184`
- `SYN_VISIT_VIS_RESTRICTED = 185`
- `SYN_VISIT_VISIBILITY = 186`
- `SYN_VISIT_WHERE_CLAUSE = 187`
- `SYN_VISIT_WHERE_CLAUSE_PLACEMENT = 188`
- `SYN_VISIT_WHERE_PREDICATE = 189`
- `SYN_MUT_KEEP = 0`
- `SYN_MUT_SKIP = 1`
- `SYN_MUT_REPLACE = 2`
- `SYN_MUT_REMOVE = 3`
- `SYN_MUT_STOP = 4`
- `SYN_MUT_ERROR = 5`
- `SYN_FOLD_KEEP = 0`
- `SYN_FOLD_SKIP = 1`
- `SYN_FOLD_REPLACE = 2`
- `SYN_FOLD_REMOVE = 3`
- `SYN_FOLD_STOP = 4`
- `SYN_FOLD_ERROR = 5`
- `SYN_HOOKS_VISIT = 1`
- `SYN_HOOKS_VISIT_MUT = 2`
- `SYN_HOOKS_FOLD = 3`
- `SYN_HOOK_ATTRIBUTES = 190`
- `SYN_HOOK_VEC = 191`
- `SYN_HOOK_KEEP = 0`
- `SYN_HOOK_SKIP = 1`
- `SYN_HOOK_REPLACE = 2`
- `SYN_HOOK_REMOVE = 3`
- `SYN_HOOK_STOP = 4`
- `SYN_HOOK_ERROR = 5`
