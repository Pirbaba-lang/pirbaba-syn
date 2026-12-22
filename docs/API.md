# API — pirbaba-syn Step 13 (0.12.1)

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
  `parse_f64(err) -> doshomik64` — overflow is an error;
  f64 is not correctly rounded for long digit strings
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
